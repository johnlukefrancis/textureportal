// Path: app/src/obs/log.ts
// Description: Frontend logging API. Creates structured loggers that dispatch to the backend run log.

import { invoke } from "@tauri-apps/api/core";
import type { AppLogLevel, AppLogRequest } from "../gen/textureportal_contract";

export type LoggerOptions = {
  request_id?: string;
};

export type Logger = {
  trace: (message: string, fields?: Record<string, unknown>) => void;
  debug: (message: string, fields?: Record<string, unknown>) => void;
  info: (message: string, fields?: Record<string, unknown>) => void;
  warn: (message: string, fields?: Record<string, unknown>) => void;
  error: (message: string, fields?: Record<string, unknown>) => void;
};

const serializeFields = (fields: Record<string, unknown> | undefined): string | null => {
  if (!fields) {
    return null;
  }
  try {
    return JSON.stringify(fields);
  } catch {
    return null;
  }
};

const dispatch = (
  level: AppLogLevel,
  target: string,
  message: string,
  requestId: string | null,
  fields: Record<string, unknown> | undefined,
): void => {
  const request: AppLogRequest = {
    level,
    target,
    message,
    request_id: requestId,
    span_id: null,
    fields_json: serializeFields(fields),
  };
  invoke("obs_log_frontend", { request }).catch(() => {
    // Fire-and-forget. Silently swallow to avoid log-caused crashes.
  });
};

export const createLogger = (baseTarget: string, options?: LoggerOptions): Logger => {
  const requestId = options?.request_id ?? null;
  return {
    trace: (message, fields) => dispatch("trace", baseTarget, message, requestId, fields),
    debug: (message, fields) => dispatch("debug", baseTarget, message, requestId, fields),
    info: (message, fields) => dispatch("info", baseTarget, message, requestId, fields),
    warn: (message, fields) => dispatch("warn", baseTarget, message, requestId, fields),
    error: (message, fields) => dispatch("error", baseTarget, message, requestId, fields),
  };
};
