import type { Translation } from '../index';

export const en: Translation = {
  nav: {
    library: 'Library',
    plugins: 'Plugins',
    amxd: 'AMXD',
    collections: 'Collections',
    wrapped: 'Wrapped',
    settings: 'Settings',
  },
  
  common: {
    search: 'Search',
    loading: 'Loading...',
    error: 'Error',
    save: 'Save',
    cancel: 'Cancel',
    delete: 'Delete',
    edit: 'Edit',
    create: 'Create',
    update: 'Update',
    close: 'Close',
    back: 'Back',
    next: 'Next',
    previous: 'Previous',
    yes: 'Yes',
    no: 'No',
    ok: 'OK',
  },
  
  library: {
    title: 'Project Library',
    searchPlaceholder: 'Search projects...',
    noProjects: 'No projects found',
    projectCount: 'projects',
    lastModified: 'Last modified',
    created: 'Created',
    duration: 'Duration',
    bpm: 'BPM',
    key: 'Key',
    tags: 'Tags',
  },
  
  project: {
    details: 'Details',
    bounces: 'Bounces',
    notes: 'Notes',
    references: 'References',
    tasks: 'Tasks',
    openInAbleton: 'Open in Ableton',
    exportCue: 'Export Cue',
    addNote: 'Add Note',
    addTask: 'Add Task',
    addReference: 'Add Reference',
  },
  
  player: {
    play: 'Play',
    pause: 'Pause',
    stop: 'Stop',
    volume: 'Volume',
    currentTime: 'Current Time',
    totalTime: 'Total Time',
  },
  
  settings: {
    title: 'Settings',
    language: 'Language',
    theme: 'Theme',
    general: 'General',
    audio: 'Audio',
    sync: 'Sync',
    about: 'About',
  },
  
  errors: {
    loadingFailed: 'Failed to load data',
    savingFailed: 'Failed to save changes',
    networkError: 'Network connection error',
    unknownError: 'An unknown error occurred',
  },
};