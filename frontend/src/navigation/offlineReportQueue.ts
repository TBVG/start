import { Location, Report } from '../types';

const DB_NAME = 'streept_navigation_v2';
const DB_VERSION = 4;
const STORE = 'pendingReports';
const MAX_PENDING = 100;

export interface PendingReport {
  clientReportId: string;
  type: Report['type'];
  location: Location;
  createdAt: number;
}

function openDb(): Promise<IDBDatabase | null> {
  if (typeof indexedDB === 'undefined') return Promise.resolve(null);
  return new Promise((resolve) => {
    const request = indexedDB.open(DB_NAME, DB_VERSION);
    request.onupgradeneeded = () => {
      const db = request.result;
      if (!db.objectStoreNames.contains('routes')) db.createObjectStore('routes', { keyPath: 'key' });
      if (!db.objectStoreNames.contains('scenes')) db.createObjectStore('scenes', { keyPath: 'key' });
      if (!db.objectStoreNames.contains('trips')) db.createObjectStore('trips', { keyPath: 'key' });
      if (!db.objectStoreNames.contains(STORE)) db.createObjectStore(STORE, { keyPath: 'clientReportId' });
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => resolve(null);
    request.onblocked = () => resolve(null);
  });
}

export async function enqueueOfflineReport(report: PendingReport): Promise<boolean> {
  const db = await openDb();
  if (!db) return false;
  try {
    const existing = await new Promise<PendingReport[]>((resolve) => {
      const request = db.transaction(STORE, 'readonly').objectStore(STORE).getAll();
      request.onsuccess = () => resolve((request.result as PendingReport[]) ?? []);
      request.onerror = () => resolve([]);
    });
    // Never silently evict an unsent community report: losing an incident report
    // is worse than refusing one extra report with a clear UI warning.
    const duplicate = existing.some((item) => item.clientReportId === report.clientReportId);
    if (!duplicate && existing.length >= MAX_PENDING) return false;
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction(STORE, 'readwrite');
      tx.objectStore(STORE).put(report);
      tx.oncomplete = () => resolve(); tx.onerror = () => reject(tx.error);
      tx.onabort = () => reject(tx.error);
    });
    return true;
  } catch { return false; }
  finally { db.close(); }
}

export async function listPendingReports(): Promise<PendingReport[]> {
  const db = await openDb();
  if (!db) return [];
  try {
    return await new Promise((resolve) => {
      const request = db.transaction(STORE, 'readonly').objectStore(STORE).getAll();
      request.onsuccess = () => resolve(((request.result as PendingReport[]) ?? []).sort((a, b) => a.createdAt - b.createdAt));
      request.onerror = () => resolve([]);
    });
  } finally { db.close(); }
}

export async function removePendingReport(clientReportId: string): Promise<void> {
  const db = await openDb();
  if (!db) return;
  try {
    await new Promise<void>((resolve) => {
      const tx = db.transaction(STORE, 'readwrite');
      tx.objectStore(STORE).delete(clientReportId);
      tx.oncomplete = () => resolve(); tx.onerror = () => resolve(); tx.onabort = () => resolve();
    });
  } finally { db.close(); }
}
