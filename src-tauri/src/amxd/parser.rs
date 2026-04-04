//! Helpers for extracting structured metadata from AMXD (Max for Live) JSON.
//!
//! Scanner отвечает за чтение бинарного заголовка и JSON по длине,
//! а этот модуль — за интерпретацию `serde_json::Value`.

use serde::Serialize;
use serde_json::Value;
use std::path::Path;

/// Single parameter extracted from AMXD patcher.
#[derive(Debug, Clone, Serialize)]
pub struct AmxdParam {
    pub name: String,
    pub param_type: Option<String>,
    pub min_val: Option<f64>,
    pub max_val: Option<f64>,
    pub default_val: Option<f64>,
    pub unit: Option<String>,
}

/// Single dependency entry from `dependency_cache`.
#[derive(Debug, Clone, Serialize)]
pub struct AmxdDependency {
    pub name: String,
    pub dep_type: String,
    pub expected_path: Option<String>,
}

/// High-level metadata used by the scanner / DB upsert.
#[derive(Debug, Clone, Serialize)]
pub struct AmxdMetadata {
    pub device_type: String, // "midi" | "audio"
    pub is_frozen: bool,
    pub params: Vec<AmxdParam>,
    pub dependencies: Vec<AmxdDependency>,
    pub description: Option<String>,
    pub max_version: Option<String>,
    pub vendor: Option<String>,
}

/// Extract AMXD metadata from parsed JSON.
///
/// - Determиниттип устройства ("midi"/"audio") по наличию аудио-объектов.
/// - Извлекает параметры (`live.*`), если они присутствуют.
/// - Извлекает `dependency_cache` (без проверки существования файлов).
/// - Флаг `is_frozen` основан на наличии `frozen_graph` в корне.
pub fn extract_metadata(path: &Path, root: &Value) -> AmxdMetadata {
    let (device_type, params) = infer_device_type_and_params(root);
    let dependencies = extract_dependencies(root);
    let is_frozen = root.get("frozen_graph").is_some();
    let description = extract_description(root).or_else(|| {
        // Фоллбек: имя файла без расширения, если JSON пуст по описанию
        path.file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
    });

    let max_version = extract_max_version(root);
    let vendor = extract_vendor(root);

    AmxdMetadata {
        device_type,
        is_frozen,
        params,
        dependencies,
        description,
        max_version,
        vendor,
    }
}

fn extract_description(root: &Value) -> Option<String> {
    let patcher = root.get("patcher")?;
    patcher
        .get("description")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn extract_max_version(root: &Value) -> Option<String> {
    let patcher = root.get("patcher")?;
    let app = patcher.get("appversion")?;
    let major = app.get("major").and_then(|v| v.as_i64())?;
    let minor = app.get("minor").and_then(|v| v.as_i64()).unwrap_or(0);
    let rev = app.get("revision").and_then(|v| v.as_i64()).unwrap_or(0);
    Some(format!("{}.{}.{}", major, minor, rev))
}

fn extract_vendor(root: &Value) -> Option<String> {
    let patcher = root.get("patcher")?;
    patcher
        .get("author")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

/// Infer device_type (midi | audio) and collect parameters from Max patcher JSON.
fn infer_device_type_and_params(root: &Value) -> (String, Vec<AmxdParam>) {
    let mut device_type = "midi".to_string();
    let mut params: Vec<AmxdParam> = Vec::new();

    let patcher = match root.get("patcher") {
        Some(p) => p,
        None => return (device_type, params),
    };

    // В разных версиях Max структура может быть `boxes: [{ \"box\": {...} }]`
    // или сразу `boxes: [{ ... }]`. Аккуратно обрабатываем оба варианта.
    let boxes = match patcher.get("boxes") {
        Some(b) => b.as_array(),
        None => return (device_type, params),
    };

    let Some(boxes) = boxes else {
        return (device_type, params);
    };

    for b in boxes {
        let box_obj = b.get("box").unwrap_or(b);
        let maxclass = box_obj
            .get("maxclass")
            .and_then(|c| c.as_str())
            .unwrap_or("");

        // Грубое определение типа устройства: наличие аудио-объектов.
        if matches!(maxclass, "adc" | "dac" | "audio") {
            device_type = "audio".to_string();
        }

        // Параметры: все live.* UI элементы считаем параметрами.
        let is_param = maxclass.starts_with("live.")
            || matches!(maxclass, "live.numbox" | "live.toggle");
        if !is_param {
            continue;
        }

        let valueof = box_obj
            .get("saved_attribute_attributes")
            .and_then(|v| v.get("valueof"))
            .unwrap_or(&Value::Null);

        let name = valueof
            .get("parameter_longname")
            .and_then(|v| v.as_str())
            .or_else(|| valueof.get("parameter_shortname").and_then(|v| v.as_str()))
            .or_else(|| box_obj.get("varname").and_then(|v| v.as_str()))
            .unwrap_or("unnamed")
            .to_string();

        let min_val = valueof.get("parameter_minimum").and_then(|v| v.as_f64());
        let max_val = valueof.get("parameter_maximum").and_then(|v| v.as_f64());

        let default_val = match valueof.get("parameter_initial") {
            Some(Value::Array(arr)) => arr.first().and_then(|v| v.as_f64()),
            Some(v) => v.as_f64(),
            None => None,
        };

        let unit = valueof
            .get("parameter_unitstyle")
            .and_then(|v| {
                if let Some(s) = v.as_str() {
                    Some(s.to_string())
                } else if let Some(n) = v.as_i64() {
                    Some(n.to_string())
                } else {
                    None
                }
            });

        params.push(AmxdParam {
            name,
            param_type: Some(maxclass.to_string()),
            min_val,
            max_val,
            default_val,
            unit,
        });
    }

    (device_type, params)
}

fn extract_dependencies(root: &Value) -> Vec<AmxdDependency> {
    let mut deps = Vec::new();
    let patcher = match root.get("patcher") {
        Some(p) => p,
        None => return deps,
    };

    let cache = match patcher.get("dependency_cache") {
        Some(c) => c.as_array(),
        None => return deps,
    };

    let Some(cache) = cache else {
        return deps;
    };

    for dep in cache {
        let name = dep.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }

        let dep_type = match name.rsplit('.').next().unwrap_or("") {
            "maxpat" | "maxhelp" | "maxproj" => "maxpat",
            "js" | "ts" => "javascript",
            "wav" | "aif" | "aiff" | "mp3" | "flac" => "audio",
            "png" | "jpg" | "jpeg" | "gif" => "image",
            _ => "other",
        }
        .to_string();

        let expected_path = dep
            .get("bootpath")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| format!("{}/{}", s, name));

        deps.push(AmxdDependency {
            name,
            dep_type,
            expected_path,
        });
    }

    deps
}

