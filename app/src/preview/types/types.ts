// Path: app/src/preview/types/types.ts
// Description: Shared preview types.

import type {
  GenerateMapsResponse,
  OutputPaths,
  OutputPathsIo,
  StatusPayload,
} from "../../gen/textureportal_contract";

export type { GenerateMapsResponse, OutputPaths, OutputPathsIo, StatusPayload };

export type ResultPayload = GenerateMapsResponse;

export type PreviewBackend = "three" | "webgpu";

export type PreviewBackendState = PreviewBackend;
