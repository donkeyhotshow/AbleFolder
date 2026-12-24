import AsyncStorage from '@react-native-async-storage/async-storage';
import type {
  Bounce,
  Marker,
  Project,
  ProjectNote,
  ProjectReference,
  ProjectTask,
  Session,
  SpotifyReference,
  Tag,
} from '../types';

type ProjectTag = { project_id: number; tag_id: number };
type LocalTables = {
  projects: Project[];
  project_notes: ProjectNote[];
  tasks: ProjectTask[];
  markers: Marker[];
  sessions: Session[];
  project_references: ProjectReference[];
  spotify_references: SpotifyReference[];
  bounces: Bounce[];
  tags: Tag[];
  project_tags: ProjectTag[];
};

export type LocalTable = keyof LocalTables;

const STORAGE_KEY = 'ablefolder.local-data.v1';
const emptyTables: LocalTables = {
  projects: [],
  project_notes: [],
  tasks: [],
  markers: [],
  sessions: [],
  project_references: [],
  spotify_references: [],
  bounces: [],
  tags: [],
  project_tags: [],
};

let writeQueue = Promise.resolve();

async function readDatabase(): Promise<LocalTables> {
  const stored = await AsyncStorage.getItem(STORAGE_KEY);
  if (!stored) return emptyTables;

  try {
    return { ...emptyTables, ...JSON.parse(stored) } as LocalTables;
  } catch {
    await AsyncStorage.removeItem(STORAGE_KEY);
    return emptyTables;
  }
}

function updateDatabase(update: (database: LocalTables) => LocalTables) {
  const operation = writeQueue.then(async () => {
    const current = await readDatabase();
    const next = update(current);
    await AsyncStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    return next;
  });
  writeQueue = operation.then(() => undefined, () => undefined);
  return operation;
}

export async function getLocalRows<K extends LocalTable>(table: K): Promise<LocalTables[K]> {
  const database = await readDatabase();
  return database[table];
}

export async function insertLocalRow<K extends Exclude<LocalTable, 'project_tags'>>(
  table: K,
  row: Omit<LocalTables[K][number], 'id'> & { id?: number }
): Promise<LocalTables[K][number]> {
  let inserted: LocalTables[K][number] | undefined;
  await updateDatabase((database) => {
    const rows = database[table] as Array<{ id?: number }>;
    const id = typeof row.id === 'number'
      ? row.id
      : Math.max(0, ...rows.map((item) => item.id ?? 0)) + 1;
    inserted = { ...row, id } as LocalTables[K][number];
    return { ...database, [table]: [...rows, inserted] };
  });
  return inserted as LocalTables[K][number];
}

export async function updateLocalRow<K extends LocalTable>(
  table: K,
  id: number,
  updates: Partial<LocalTables[K][number]>
): Promise<LocalTables[K][number]> {
  let updated: LocalTables[K][number] | undefined;
  await updateDatabase((database) => {
    const rows = database[table] as Array<{ id: number }>;
    const nextRows = rows.map((row) => {
      if (row.id !== id) return row;
      updated = { ...row, ...updates } as LocalTables[K][number];
      return updated;
    });
    if (!updated) throw new Error('Item not found on this device');
    return { ...database, [table]: nextRows };
  });
  return updated as LocalTables[K][number];
}

export async function deleteLocalRow<K extends LocalTable>(table: K, id: number) {
  await updateDatabase((database) => {
    const rows = database[table] as Array<{ id?: number }>;
    return { ...database, [table]: rows.filter((row) => row.id !== id) };
  });
}

export async function updateProjectTags(projectId: number, tagId: number, add: boolean) {
  await updateDatabase((database) => {
    const exists = database.project_tags.some(
      (relation) => relation.project_id === projectId && relation.tag_id === tagId
    );
    const project_tags = add
      ? exists ? database.project_tags : [...database.project_tags, { project_id: projectId, tag_id: tagId }]
      : database.project_tags.filter(
          (relation) => relation.project_id !== projectId || relation.tag_id !== tagId
        );
    return { ...database, project_tags };
  });
}
