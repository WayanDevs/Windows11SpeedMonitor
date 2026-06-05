import { listen } from "@tauri-apps/api/event";
window.addEventListener('contextmenu', (e) => {
  e.preventDefault();
});
interface NetworkPayload {
  download: number;
  upload: number;
}

const downloadEl = document.getElementById("download")!;
const uploadEl = document.getElementById("upload")!;

function formatBytes(bytes: number): string {
  if (bytes < 1024) {
    return `${bytes} B/s`;
  }

  if (bytes < 1024 * 1024) {
    return `${(bytes / 1024).toFixed(1)} KB/s`;
  }

  if (bytes < 1024 * 1024 * 1024) {
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB/s`;
  }

  return `${(bytes / (1024 * 1024 * 1024)).toFixed(1)} GB/s`;
}

listen<NetworkPayload>("network-update", (event) => {
  downloadEl.textContent =
    `↓ ${formatBytes(event.payload.download)}`;

  uploadEl.textContent =
    `↑ ${formatBytes(event.payload.upload)}`;
});