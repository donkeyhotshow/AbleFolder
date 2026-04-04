import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import { en } from './locales/en';
import { uk } from './locales/uk';

export type Language = 'en' | 'uk';

export interface Translation {
  // Navigation
  nav: {
    library: string;
    plugins: string;
    amxd: string;
    collections: string;
    wrapped: string;
    settings: string;
  };
  
  // Common
  common: {
    search: string;
    loading: string;
    error: string;
    save: string;
    cancel: string;
    delete: string;
    edit: string;
    create: string;
    update: string;
    close: string;
    back: string;
    next: string;
    previous: string;
    yes: string;
    no: string;
    ok: string;
  };
  
  // Library
  library: {
    title: string;
    searchPlaceholder: string;
    noProjects: string;
    projectCount: string;
    lastModified: string;
    created: string;
    duration: string;
    bpm: string;
    key: string;
    tags: string;
  };
  
  // Project
  project: {
    details: string;
    bounces: string;
    notes: string;
    references: string;
    tasks: string;
    openInAbleton: string;
    exportCue: string;
    addNote: string;
    addTask: string;
    addReference: string;
  };
  
  // Audio Player
  player: {
    play: string;
    pause: string;
    stop: string;
    volume: string;
    currentTime: string;
    totalTime: string;
  };
  
  // Settings
  settings: {
    title: string;
    language: string;
    theme: string;
    general: string;
    audio: string;
    sync: string;
    about: string;
  };
  
  // Error messages
  errors: {
    loadingFailed: string;
    savingFailed: string;
    networkError: string;
    unknownError: string;
  };
}

const translations: Record<Language, Translation> = {
  en,
  uk,
};

interface I18nStore {
  language: Language;
  setLanguage: (lang: Language) => void;
  t: Translation;
}

export const useI18n = create<I18nStore>()(
  persist(
    (set, get) => ({
      language: 'en',
      setLanguage: (lang: Language) => {
        set({ 
          language: lang, 
          t: translations[lang] 
        });
      },
      t: translations.en,
    }),
    {
      name: 'AbleFolder-language',
      onRehydrateStorage: () => (state) => {
        if (state) {
          // Update translation object after rehydration
          state.t = translations[state.language];
        }
      },
    }
  )
);

// Helper function for components
export const useTranslation = () => {
  const { t, language, setLanguage } = useI18n();
  return { t, language, setLanguage };
};
