// Path: app/src/drop/file_input.ts
// Description: Drop view file input handling.

import type { TextureInput } from "../platform/derive";

export const extractTextureInput = (file: File | undefined | null): TextureInput | null => {
  if (!file) {
    return null;
  }
  const maybePath = (file as File & { path?: string }).path;
  if (typeof maybePath === "string" && maybePath.length > 0) {
    return { kind: "path", path: maybePath };
  }
  return { kind: "file", file };
};
