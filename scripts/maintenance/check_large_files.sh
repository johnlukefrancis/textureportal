#!/usr/bin/env bash
set -euo pipefail

rg --files -g "*.py" -g "*.rs" -g "*.ts" \
  | while read -r file; do
      printf "%s\t%s\n" "$(wc -l < "$file")" "$file"
    done \
  | awk '$1 > 250' \
  | sort -nr
