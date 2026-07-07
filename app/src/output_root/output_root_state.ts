// Path: app/src/output_root/output_root_state.ts
// Description: LocalStorage persistence for output root override.

const STORAGE_KEY = "textureportal_output_root";

export const readOutputRootPath = (): string | null => {
  try {
    const value = localStorage.getItem(STORAGE_KEY);
    if (value && value.trim().length > 0) {
      return value;
    }
  } catch {
    // localStorage unavailable
  }
  return null;
};

export const writeOutputRootPath = (path: string | null): void => {
  try {
    if (path) {
      localStorage.setItem(STORAGE_KEY, path);
    } else {
      localStorage.removeItem(STORAGE_KEY);
    }
  } catch {
    // localStorage unavailable
  }
};
