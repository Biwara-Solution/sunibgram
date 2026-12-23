'use client';

import { useCallback, useEffect, useMemo, useRef, useState } from 'react';

import { renewSession } from '@/lib/auth/session';

export type WebSocketStatus =
  | 'idle'
  | 'connecting'
  | 'open'
  | 'closed'
  | 'reconnecting'
  | 'error';

export interface ClientEnvelope<EventName extends string = string> {
  event: EventName;
  [key: string]: unknown;
}

export interface ServerEnvelope<EventName extends string = string, Data = unknown> {
  event: EventName;
  data: Data;
}

export interface SocketErrorPayload {
  message: string;
}

export type SocketErrorMessage = ServerEnvelope<'socket:error', SocketErrorPayload>;

export interface UseWebSocketOptions {
  accessToken: string | null;
  url?: string;
  reconnect?: boolean;
  baseReconnectDelayMs?: number;
  maxReconnectDelayMs?: number;
  onMessage?: (message: ServerEnvelope) => void;
  onErrorMessage?: (error: SocketErrorPayload) => void;
}

export interface UseWebSocketResult {
  status: WebSocketStatus;
  lastError: string | null;
  closeCode: number | null;
  sendJson: <Message extends ClientEnvelope>(message: Message) => boolean;
  connect: () => void;
  disconnect: () => void;
}

function getDefaultWsUrl(): string {
  if (typeof window === 'undefined') return 'ws://localhost:8080/ws';
  const base =
    process.env.NEXT_PUBLIC_SOCKET_URL ||
    process.env.NEXT_PUBLIC_API_URL ||
    'http://localhost:8080';
  return `${base.replace(/^http/, 'ws').replace(/\/$/, '')}/ws`;
}

function getReconnectDelayMs(
  attempt: number,
  baseReconnectDelayMs: number,
  maxReconnectDelayMs: number,
): number {
  // Half of the wait is random, so a server restart does not bring everyone back at once.
  const delayMs = Math.min(maxReconnectDelayMs, baseReconnectDelayMs * 2 ** attempt);
  return delayMs / 2 + Math.random() * (delayMs / 2);
}

function parseServerMessage(raw: string): ServerEnvelope | null {
  try {
    const parsed: unknown = JSON.parse(raw);
    if (
      typeof parsed !== 'object' ||
      parsed === null ||
      !('event' in parsed) ||
      typeof (parsed as { event: unknown }).event !== 'string'
    ) {
      return null;
    }
    return parsed as ServerEnvelope;
  } catch {
    return null;
  }
}

export function useWebSocket({
  accessToken,
  url,
  reconnect = true,
  baseReconnectDelayMs = 500,
  maxReconnectDelayMs = 30_000,
  onMessage,
  onErrorMessage,
}: UseWebSocketOptions): UseWebSocketResult {
  const resolvedUrl = url ?? getDefaultWsUrl();
  const signedIn = accessToken !== null;

  const socketRef = useRef<WebSocket | null>(null);
  const reconnectTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const reconnectAttemptRef = useRef(0);
  const intentionallyClosedRef = useRef(false);
  const tokenRef = useRef(accessToken);
  const connectRef = useRef<() => void>(() => {});
  const onMessageRef = useRef(onMessage);
  const onErrorMessageRef = useRef(onErrorMessage);

  const [status, setStatus] = useState<WebSocketStatus>('idle');
  const [lastError, setLastError] = useState<string | null>(null);
  const [closeCode, setCloseCode] = useState<number | null>(null);

  // A renewed token is used for the next connection; the open one stays.
  useEffect(() => { tokenRef.current = accessToken; }, [accessToken]);
  useEffect(() => { onMessageRef.current = onMessage; }, [onMessage]);
  useEffect(() => { onErrorMessageRef.current = onErrorMessage; }, [onErrorMessage]);

  const clearReconnectTimer = useCallback((): void => {
    if (reconnectTimerRef.current !== null) {
      clearTimeout(reconnectTimerRef.current);
      reconnectTimerRef.current = null;
    }
  }, []);

  const disconnect = useCallback((): void => {
    intentionallyClosedRef.current = true;
    clearReconnectTimer();
    if (socketRef.current !== null) {
      socketRef.current.close(1000, 'Client disconnect');
      socketRef.current = null;
    }
    setStatus('closed');
  }, [clearReconnectTimer]);

  const connect = useCallback((): void => {
    if (!signedIn || !tokenRef.current) {
      setStatus('idle');
      return;
    }
    const currentSocket = socketRef.current;
    if (
      currentSocket?.readyState === WebSocket.OPEN ||
      currentSocket?.readyState === WebSocket.CONNECTING
    ) {
      return;
    }

    intentionallyClosedRef.current = false;
    clearReconnectTimer();
    setStatus(reconnectAttemptRef.current > 0 ? 'reconnecting' : 'connecting');
    setLastError(null);

    const socket = new WebSocket(resolvedUrl, ['sunibgram.access.v1', tokenRef.current]);
    socketRef.current = socket;

    let opened = false;
    socket.onopen = (): void => {
      opened = true;
      reconnectAttemptRef.current = 0;
      setStatus('open');
      setCloseCode(null);
    };

    socket.onmessage = (event: MessageEvent<string>): void => {
      const message = parseServerMessage(event.data);
      if (message === null) {
        setLastError('Received invalid WebSocket message');
        return;
      }
      if (message.event === 'socket:error') {
        const errorMessage = message as SocketErrorMessage;
        setLastError(errorMessage.data.message);
        onErrorMessageRef.current?.(errorMessage.data);
        return;
      }
      onMessageRef.current?.(message);
    };

    socket.onerror = (): void => {
      setStatus('error');
      setLastError('WebSocket connection error');
    };

    socket.onclose = (event: CloseEvent): void => {
      if (socketRef.current === socket) {
        socketRef.current = null;
      }
      setCloseCode(event.code);

      if (intentionallyClosedRef.current || !reconnect) {
        setStatus('closed');
        return;
      }
      const delayMs = getReconnectDelayMs(
        reconnectAttemptRef.current,
        baseReconnectDelayMs,
        maxReconnectDelayMs,
      );
      reconnectAttemptRef.current += 1;
      setStatus('reconnecting');
      reconnectTimerRef.current = setTimeout(async () => {
        // A refused connection looks the same as an expired token, so renew before trying again.
        if (!opened && (await renewSession()).status === 'revoked') return;
        if (!intentionallyClosedRef.current) connectRef.current();
      }, delayMs);
    };
  }, [
    signedIn,
    baseReconnectDelayMs,
    clearReconnectTimer,
    maxReconnectDelayMs,
    reconnect,
    resolvedUrl,
  ]);

  const sendJson = useCallback(<Message extends ClientEnvelope>(message: Message): boolean => {
    const socket = socketRef.current;
    if (socket?.readyState !== WebSocket.OPEN) {
      setLastError('WebSocket is not open');
      return false;
    }
    socket.send(JSON.stringify(message));
    return true;
  }, []);

  useEffect(() => {
    connectRef.current = connect;
    connect();
    return () => {
      intentionallyClosedRef.current = true;
      clearReconnectTimer();
      const socket = socketRef.current;
      if (socket !== null) {
        if (socket.readyState === WebSocket.CONNECTING) {
          socket.addEventListener('open', () => {
            socket.close(1000, 'Component unmounted');
          });
        } else if (socket.readyState === WebSocket.OPEN) {
          socket.close(1000, 'Component unmounted');
        }
        socketRef.current = null;
      }
    };
  }, [clearReconnectTimer, connect]);

  useEffect(() => {
    const reconnectNow = (): void => {
      if (document.visibilityState !== 'visible' || intentionallyClosedRef.current) return;
      reconnectAttemptRef.current = 0;
      connect();
    };
    window.addEventListener('online', reconnectNow);
    document.addEventListener('visibilitychange', reconnectNow);
    return () => {
      window.removeEventListener('online', reconnectNow);
      document.removeEventListener('visibilitychange', reconnectNow);
    };
  }, [connect]);

  return useMemo(
    () => ({ status, lastError, closeCode, sendJson, connect, disconnect }),
    [closeCode, connect, disconnect, lastError, sendJson, status],
  );
}
