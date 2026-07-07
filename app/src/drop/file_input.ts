// Path: app/src/drop/file_input.ts
// Description: Drop view file input handling.

export const extractFilePath = (file: File | undefined | null): string | null => {
  if (!file) {
    return null;
  }
  const maybePath = (file as File & { path?: string }).path;
  return typeof maybePath === "string" && maybePath.length > 0 ? maybePath : null;
};
