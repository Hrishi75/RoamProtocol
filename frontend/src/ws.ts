import { WS_URL } from './config';
import type { WsServerMessage } from './types';

let socket: WebSocket | null = null;
let reconnectTimer: ReturnType<typeof setTimeout> | null = null;

export function initWebSocket(
  token: string,
  onMessage: (msg: WsServerMessage) => void,
): void {
  if (socket) {
    socket.close();
  }

  socket = new WebSocket(`${WS_URL}?token=${token}`);

  socket.onopen = () => {
    console.log('WebSocket connected');
    if (reconnectTimer) {
      clearTimeout(reconnectTimer);
      reconnectTimer = null;
    }
  };

  socket.onmessage = (event) => {
    try {
      const msg: WsServerMessage = JSON.parse(event.data);
      onMessage(msg);
    } catch (e) {
      console.warn('Invalid WS message:', event.data);
    }
  };

  socket.onclose = () => {
    console.log('WebSocket disconnected, reconnecting in 3s...');
    reconnectTimer = setTimeout(() => initWebSocket(token, onMessage), 3000);
  };

  socket.onerror = (err) => {
    console.error('WebSocket error:', err);
    socket?.close();
  };
}

export function sendPositionUpdate(latitude: number, longitude: number): void {
  if (socket && socket.readyState === WebSocket.OPEN) {
    socket.send(
      JSON.stringify({
        type: 'position_update',
        latitude,
        longitude,
      }),
    );
  }
}
