import axios, { type AxiosAdapter, type InternalAxiosRequestConfig } from 'axios';
import { axiosInstance } from '@/api/axios.ts';

// The request the panel makes when it opens a server: GET /api/client/servers/<id>.
// <id> is the server's UUID or short ID, the same one that appears in the page URL.
const SERVER_REQUEST = /^\/api\/client\/servers\/([0-9a-f-]{8,36})$/i;
// The page URL of a server: /server/<id>/...
const SERVER_PAGE = /^\/server\/([^/]+)/;

const hiddenByServer = new Map<string, Set<string>>();

async function loadHidden(serverId: string): Promise<void> {
  try {
    const { data } = await axiosInstance.get(
      `/api/client/servers/${serverId}/extensions/dev.tylerbravin.tabvisibility/hidden`,
    );
    hiddenByServer.set(serverId, new Set<string>(data.paths ?? []));
  } catch {
    // If the list can't be loaded, show every tab rather than block the server page.
    hiddenByServer.delete(serverId);
  }
}

/**
 * Makes the panel's server request also load that server's hidden-tab list, and only
 * resolve once both are done. The panel builds the sidebar right after the server loads,
 * so the list is always ready in time and hidden tabs never flash up.
 */
export function attachHiddenListLoader(config: InternalAxiosRequestConfig): void {
  if ((config.method ?? 'get').toLowerCase() !== 'get') return;
  const match = config.url?.match(SERVER_REQUEST);
  if (!match) return;

  const serverId = match[1];
  const send: AxiosAdapter = axios.getAdapter(config.adapter ?? axios.defaults.adapter);
  config.adapter = async (requestConfig) => {
    const [response] = await Promise.all([send(requestConfig), loadHidden(serverId)]);
    return response;
  };
}

/** Whether the server open in the page hides the tab with this route path. */
export function isHiddenOnCurrentServer(path: string): boolean {
  const serverId = window.location.pathname.match(SERVER_PAGE)?.[1];
  return !!serverId && !!hiddenByServer.get(serverId)?.has(path);
}
