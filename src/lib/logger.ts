// Check if we're running in Tauri environment
const isTauri = typeof window !== 'undefined' && (window as any).__TAURI__;

// Lazy import Tauri logger only when needed
let tauriLogger: any = null;

const getTauriLogger = async () => {
  if (!isTauri) return null;
  if (!tauriLogger) {
    try {
      tauriLogger = await import('@tauri-apps/plugin-log');
    } catch (error) {
      console.warn('Failed to load Tauri logger:', error);
      return null;
    }
  }
  return tauriLogger;
};

/**
 * Universal logger that works in both Tauri and browser environments
 */
export const logger = {
  info: async (message: string, ...args: any[]) => {
    const fullMessage = args.length > 0 ? `${message} ${JSON.stringify(args)}` : message;
    
    if (isTauri) {
      const tauri = await getTauriLogger();
      if (tauri) {
        tauri.info(fullMessage);
        return;
      }
    }
    
    console.info(fullMessage);
  },
  
  warn: async (message: string, ...args: any[]) => {
    const fullMessage = args.length > 0 ? `${message} ${JSON.stringify(args)}` : message;
    
    if (isTauri) {
      const tauri = await getTauriLogger();
      if (tauri) {
        tauri.warn(fullMessage);
        return;
      }
    }
    
    console.warn(fullMessage);
  },
  
  error: async (message: string, ...args: any[]) => {
    const fullMessage = args.length > 0 ? `${message} ${JSON.stringify(args)}` : message;
    
    if (isTauri) {
      const tauri = await getTauriLogger();
      if (tauri) {
        tauri.error(fullMessage);
        return;
      }
    }
    
    console.error(fullMessage);
  },
  
  debug: async (message: string, ...args: any[]) => {
    const fullMessage = args.length > 0 ? `${message} ${JSON.stringify(args)}` : message;
    
    if (isTauri) {
      const tauri = await getTauriLogger();
      if (tauri) {
        tauri.debug(fullMessage);
        return;
      }
    }
    
    console.debug(fullMessage);
  }
};