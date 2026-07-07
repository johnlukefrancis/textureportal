// Path: app/src/tile_checker/types.ts
// Description: Tile checker types.

import type {
  GenerateMapsResponse,
  OutputPaths,
  StatusPayload,
  StatusState,
  TileabilityReport,
} from "../gen/textureportal_contract";

export type { GenerateMapsResponse, OutputPaths, StatusPayload, StatusState, TileabilityReport };

export type TileCheckerStatusState = StatusState;

export type TileCheckerStatusPayload = StatusPayload;

export type TileCheckerOutputPaths = OutputPaths;

export type TileCheckerResultPayload = GenerateMapsResponse;

export type TileCheckerViewState = {
  pan: { x: number; y: number };
  zoom: number;
  tilesPerView: number;
};

export type TileCheckerBackendKind = "webgpu" | "canvas2d";

export type TileCheckerUrlCandidates = {
  baseColor: string[];
};
