export type ProjectStatus = 'Sketch' | 'Write' | 'Arrange' | 'Mix' | 'Master' | 'Done';

export interface Project {
  id: number;
  name: string;
  project_path: string;
  genre_label: string;
  musical_key: string;
  camelot_key: string | null;
  status: ProjectStatus;
  rating: number | null;
  bpm: number | null;
  in_rotation: boolean;
  notes: string;
  artwork_path: string | null;
  current_set_path: string | null;
  archived: boolean;
  missing: boolean;
  is_duplicate: boolean;
  progress: number | null;
  health_score: number;
  health_level: 'excellent' | 'good' | 'fair' | 'poor';
  last_worked_on: string | null;
  created_at: string;
  updated_at: string;
  tags: Tag[];
  cover_type: 'none' | 'generated' | 'uploaded' | 'moodboard';
  cover_locked: boolean;
  cover_seed: string | null;
  cover_style_preset: string;
  cover_asset_id: number | null;
  cover_updated_at: string | null;
  has_missing_deps: boolean;
  als_parsed_at: number | null;
  live_version: string | null;
  pinned_bounce_id: number | null;
}

export interface AlignmentResult {
  status: string;
  reference?: string;
  delayed?: string;
  output?: string;
  offsetSamples?: number;
  offsetSeconds?: number;
  sampleRate?: number;
  method?: string;
  correlation?: number;
  error?: string;
}

export interface BatchAlignmentResult {
  status: string;
  results: AlignmentResult[];
  error?: string;
}

export interface AlignmentSettings {
  audio_alignment_path: string | null;
}

export interface ProjectDetail {
  project: Project;
  sets: AbletonSet[];
  bounces: Bounce[];
  sessions: Session[];
}

export interface AbletonSet {
  id: number;
  project_id: number;
  set_path: string;
  modified_time: string;
}

export interface Bounce {
  id: number;
  project_id: number;
  bounce_path: string;
  modified_time: string;
  duration_seconds: number | null;
}

export interface Tag {
  id: number;
  name: string;
}

export interface Session {
  id: number;
  project_id: number;
  started_at: string;
  ended_at: string | null;
  duration_seconds: number | null;
  note: string;
  source: 'manual' | 'auto';
  als_path: string | null;
  last_event_at: number | null;
}

export interface Setting {
  key: string;
  value: string;
}

export interface ScanSummary {
  found: number;
  new: number;
  updated: number;
  missing: number;
  errors: string[];
}

export interface DiscoveredProject {
  path: string;
  name: string;
  genre_label: string;
}

export interface ProjectFilters {
  statuses?: string[];
  tag_ids?: number[];
  tags_mode?: 'any' | 'all';
  genres?: string[];
  in_rotation?: boolean;
  duplicates_only?: boolean;
  favorites_only?: boolean;
  min_rating?: number;
  bpm_min?: number;
  bpm_max?: number;
  has_export?: boolean;
  in_collections?: number[];
  updated_since_days?: number;
  search_query?: string;
  show_archived?: boolean;
  sort_by?: string;
  sort_dir?: string;
  no_bounce?: boolean;
  stale_projects?: boolean;
  missing_artwork?: boolean;
}

export interface WrappedTopItem {
  name: string;
  count: number;
}

export interface WrappedMonthStat {
  month: string;
  hours: number;
}

export interface WrappedStats {
  year: number;
  projects_created: number;
  total_hours: number;
  most_productive_month: WrappedMonthStat | null;
  top_plugins: WrappedTopItem[];
  top_keys: WrappedTopItem[];
  top_amxd: WrappedTopItem[];
  bpm_distribution: WrappedTopItem[];
  projects_done: number;
}

export interface IncompleteSession {
  session: Session;
  project_name: string;
}

// в”Ђв”Ђ Studio Timeline types в”Ђв”Ђ

export type MarkerType = 'note' | 'mix' | 'task' | 'idea' | 'issue' | 'als_locator';

export interface Marker {
  id: number;
  project_id: number;
  bounce_id: number | null;
  timestamp_seconds: number;
  type: MarkerType;
  text: string;
  created_at: string;
  updated_at: string;
}

export type TaskCategory = 'Drums' | 'Bass' | 'Synths' | 'Arrangement' | 'Mix' | 'Master' | 'Release';

export interface ProjectTask {
  id: number;
  project_id: number;
  title: string;
  done: boolean;
  category: TaskCategory;
  linked_marker_id: number | null;
  linked_timestamp_seconds: number | null;
  created_at: string;
  updated_at: string;
}

export interface ProjectReference {
  id: number;
  project_id: number;
  url: string;
  title: string | null;
  notes: string;
  created_at: string;
  updated_at: string;
}

export interface Collection {
  id: number;
  name: string;
  description: string;
  created_at: string;
  updated_at: string;
}

export interface SmartCollection {
  id: number;
  name: string;
  rules_json: string;
  is_pinned: boolean;
  created_at: string;
  updated_at: string;
}

export interface LiveInstallation {
  id: number;
  version: string;
  install_path: string;
  platform: string;
  is_default: boolean;
  last_scanned_at: string;
  created_at: string;
  updated_at: string;
}

export interface SimilarProject {
  project: Project;
  score: number;
  reasons: string[];
}

export interface HealthOverview {
  total_projects: number;
  healthy_projects: number;
  projects_with_issues: number;
  projects_missing_deps: number;
  projects_without_bounce: number;
  projects_with_duplicates: number;
  missing_samples: number;
  orphan_samples: number;
  missing_plugins: number;
}

export interface HealthIssue {
  project_id: number;
  project_name: string;
  issue_type: string;
  severity: 'info' | 'warning' | 'error';
  message: string;
  count: number;
}

/** alm.json payload вЂ” Ableton-Live-Manager interop */
export interface AlmJsonData {
  tags?: string[] | null;
  genre?: string | null;
  bpm?: number | null;
  key?: string | null;
  rating?: number | null;
  notes?: string | null;
  created?: string | null;
  modified?: string | null;
}

export interface MoodBoardPin {
  id: number;
  project_id: number;
  asset_id: number;
  sort_order: number;
  created_at: string;
  stored_path: string;
  original_filename: string;
}

export interface ProjectNote {
  id: number;
  project_id: number;
  content: string;
  created_at: string;
  updated_at: string;
}

export interface SpotifyReference {
  id: number;
  project_id: number;
  spotify_id: string;
  spotify_type: 'track' | 'album';
  name: string;
  artist_name: string;
  album_name: string;
  album_art_url: string;
  duration_ms: number | null;
  spotify_url: string;
  notes: string;
  created_at: string;
  updated_at: string;
}

export interface SpotifySearchResult {
  spotify_id: string;
  spotify_type: 'track' | 'album';
  name: string;
  artist_name: string;
  album_name: string;
  album_art_url: string;
  duration_ms: number | null;
  spotify_url: string;
}

export interface SpotifyAuthStatus {
  logged_in: boolean;
  display_name: string | null;
  is_premium: boolean;
}

// в”Ђв”Ђ SoundCloud types в”Ђв”Ђ

export interface SoundCloudAuthStatus {
  logged_in: boolean;
  username: string | null;
}

export interface SoundCloudUploadResult {
  permalink_url: string;
  title: string;
}

// в”Ђв”Ђ ALS Parsing types в”Ђв”Ђ

export interface PluginInfo {
  name: string;
  plugin_type: string;
  installed?: boolean;
}

export interface ProjectMapNode {
  id: number;
  name: string;
  track_type: string;
  plugins: string[];
  children: ProjectMapNode[];
}

export interface ProjectMap {
  project_id: number;
  tracks: ProjectMapNode[];
}

export interface ProjectVersion {
  hash: string;
  timestamp: number;
  message: string;
}

export interface SampleInfo {
  path: string;
  filename: string;
  is_missing: boolean;
}

// в”Ђв”Ђ Scan Progress types в”Ђв”Ђ

export interface ScanProgress {
  current: number;
  total: number;
  project_name: string;
  stage: 'scanning' | 'generating_covers' | 'complete';
}

export type AssetType = 'image' | 'audio' | 'generic';

export interface ProjectAsset {
  id: number;
  project_id: number;
  original_filename: string;
  stored_path: string;
  asset_type: AssetType;
  tags: string;
  created_at: string;
  updated_at: string;
}

// в”Ђв”Ђ Cloud Sync types в”Ђв”Ђ

export interface AuthStatus {
  logged_in: boolean;
  email: string | null;
  user_id: string | null;
  configured: boolean;
}

export interface SyncStatus {
  enabled: boolean;
  pending_push: number;
  last_push_at: string | null;
  last_pull_at: string | null;
}

// в”Ђв”Ђ License types в”Ђв”Ђ

export type LicenseStatus = 'TrialActive' | 'TrialExpired' | 'Activated' | 'Expired' | 'OfflineGrace';

export interface LicenseInfo {
  status: LicenseStatus;
  days_remaining: number | null;
  checkout_url: string;
  license_key_masked: string | null;
}
