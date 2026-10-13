/// <reference types="vite/client" />

interface ImportMetaEnv {
  readonly VITE_API_URL?: string;
  readonly VITE_WS_URL?: string;
  readonly VITE_SCENE_TILE_URL?: string;
  readonly VITE_OFFLINE_MAP_CACHE?: string;
  readonly VITE_MAP_TILE_URL?: string;
  readonly VITE_MAP_LABEL_TILE_URL?: string;
}

interface ImportMeta {
  readonly env: ImportMetaEnv;
}
