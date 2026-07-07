#!/usr/bin/env node

const pad = (value) => String(value).padStart(2, "0");

const offsetToken = (date) => {
  const total = -date.getTimezoneOffset();
  const sign = total >= 0 ? "+" : "-";
  const abs = Math.abs(total);
  return `UTC${sign}${pad(Math.floor(abs / 60))}:${pad(abs % 60)}`;
};

const localToken = (date) => {
  const hh = pad(date.getHours());
  const mm = pad(date.getMinutes());
  const dd = pad(date.getDate());
  const mon = pad(date.getMonth() + 1);
  const yyyy = date.getFullYear();
  return `[${hh}:${mm} ${dd}/${mon}/${yyyy}]`;
};

const now = new Date();
const zone = Intl.DateTimeFormat().resolvedOptions().timeZone || "local";

console.log(`local: ${localToken(now)}`);
console.log(`timezone: ${zone} (${offsetToken(now)})`);
console.log(`iso_utc: ${now.toISOString()}`);
