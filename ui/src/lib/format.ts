// Formatting for sizes, speeds and times. Numbers only; the words around
// them are translated where they are used.

import { language } from "./i18n";

function decimal(value: number, digits: number, padded: boolean): string {
  return value.toLocaleString(language.value, {
    minimumFractionDigits: padded ? digits : 0,
    maximumFractionDigits: digits,
    useGrouping: false,
  });
}

/** The unit for `bytes`, and how many bytes one of them is. */
function unit(bytes: number): [string, number] {
  // From 999.5 MB on, so it never reads "1000 MB".
  return bytes >= 999_500_000 ? ["GB", 1_000_000_000] : ["MB", 1_000_000];
}

// `padded` keeps the decimals of a changing number, so its width stays.
function inUnit(bytes: number, [name, one]: [string, number], padded: boolean): string {
  const value = bytes / one;
  return decimal(value, name === "MB" && value >= 100 ? 0 : 1, padded);
}

/** "12.3 MB", "332 MB" or "3 GB" */
export function size(bytes: number, padded = false): string {
  const of = unit(bytes);
  return `${inUnit(bytes, of, padded)}\u00a0${of[0]}`;
}

/** How much of `total` is done, from 0 to 1; 0 when the total isn't known. */
export function fraction(done: number, total: number | null): number {
  if (!total || total <= 0) return 0;
  return Math.min(1, done / total);
}

/** "27%", or "27 %" where the language writes it apart. */
export function percent(part: number): string {
  // Rounded down, so 100% means it is all there.
  const whole = Math.floor(Math.min(1, Math.max(0, part)) * 100 + 1e-6);
  return (whole / 100).toLocaleString(language.value, { style: "percent" });
}

/** "12.3 / 45.6 MB", or just the amount when the total isn't known. */
export function amount(done: number, total: number | null): string {
  if (!total || total <= 0) return size(done, true);
  const of = unit(total);
  return `${inUnit(done, of, true)} / ${inUnit(total, of, true)}\u00a0${of[0]}`;
}

/** "45s", "12m 05s" or "1h 02m". */
export function duration(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  const two = (n: number) => String(n).padStart(2, "0");
  if (s < 60) return `${s}s`;
  if (s < 3600) return `${Math.floor(s / 60)}m ${two(s % 60)}s`;
  return `${Math.floor(s / 3600)}h ${two(Math.floor((s % 3600) / 60))}m`;
}

/** A video's length as players write it: "9:57" or "1:02:03". */
export function clock(seconds: number): string {
  const s = Math.max(0, Math.round(seconds));
  const two = (n: number) => String(n).padStart(2, "0");
  const [h, m] = [Math.floor(s / 3600), Math.floor((s % 3600) / 60)];
  return h > 0 ? `${h}:${two(m)}:${two(s % 60)}` : `${m}:${two(s % 60)}`;
}
