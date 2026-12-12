// Metadata out of a patient photo before it leaves the browser (QA-9, ASVS V5). A phone photo carries EXIF: often the
// place it was taken (GPS), which for a photo taken at home is the patient's address, and the camera, the time and
// sometimes a thumbnail. None of that is needed to recognise a face. This works on the bytes only: nothing decodes or
// re-encodes the image, so the picture is unchanged, and the server, which never parses an image (photos_store.rs),
// stores exactly what is sent.
//
// JPEG: keep the segments that decide how the image is drawn (APP0 JFIF, an APP2 ICC profile, APP14 Adobe, the tables,
// the frame and the scans) and drop every other APPn (EXIF and XMP in APP1, MPF in APP2, IPTC in APP13 and the rest) and
// comments; stop at the end of the image, so a second image appended after it (an MPF thumbnail or depth map) goes too.
// The EXIF orientation is kept, rewritten as a minimal EXIF with that one tag, so a photo taken on its side is still
// drawn upright (H-017). PNG: drop the text, time and EXIF chunks; an orientation is kept the same way.
//
// A file that does not read as either gives null: the page refuses it rather than send it unread.

/** The byte at `i`, or -1 past the end: every read is bounded, so a short file reads as malformed, never as zeros. */
const byteAt = (b: Uint8Array, i: number): number => b[i] ?? -1;

const enc = new TextEncoder();
const ascii = (s: string) => enc.encode(s);

function startsWith(b: Uint8Array, at: number, prefix: Uint8Array): boolean {
  if (at + prefix.length > b.length) return false;
  return prefix.every((x, i) => byteAt(b, at + i) === x);
}

function concat(parts: Uint8Array[]): Uint8Array<ArrayBuffer> {
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const p of parts) {
    out.set(p, at);
    at += p.length;
  }
  return out;
}

/** The orientation (1 to 8) in a TIFF structure (EXIF), or 1 when it has none or cannot be read. */
export function tiffOrientation(t: Uint8Array): number {
  if (t.length < 8) return 1;
  const little = byteAt(t, 0) === 0x49 && byteAt(t, 1) === 0x49;
  if (!little && !(byteAt(t, 0) === 0x4d && byteAt(t, 1) === 0x4d)) return 1;
  const u16 = (i: number) =>
    little
      ? byteAt(t, i) | (byteAt(t, i + 1) << 8)
      : (byteAt(t, i) << 8) | byteAt(t, i + 1);
  const u32 = (i: number) =>
    little
      ? (byteAt(t, i) |
          (byteAt(t, i + 1) << 8) |
          (byteAt(t, i + 2) << 16) |
          (byteAt(t, i + 3) << 24)) >>>
        0
      : ((byteAt(t, i) << 24) |
          (byteAt(t, i + 1) << 16) |
          (byteAt(t, i + 2) << 8) |
          byteAt(t, i + 3)) >>>
        0;
  const ifd = u32(4);
  if (ifd + 2 > t.length) return 1;
  const count = u16(ifd);
  for (let k = 0; k < count; k++) {
    const e = ifd + 2 + k * 12;
    if (e + 12 > t.length) return 1;
    if (u16(e) === 0x0112 && u16(e + 2) === 3) {
      const v = u16(e + 8);
      return v >= 1 && v <= 8 ? v : 1;
    }
  }
  return 1;
}

/** A TIFF structure (big-endian) holding only an orientation: 26 bytes. */
export function tiffWithOrientation(o: number): Uint8Array {
  return new Uint8Array([
    0x4d,
    0x4d,
    0x00,
    0x2a,
    0x00,
    0x00,
    0x00,
    0x08, // header, the first IFD at 8
    0x00,
    0x01, // one entry
    0x01,
    0x12,
    0x00,
    0x03,
    0x00,
    0x00,
    0x00,
    0x01,
    0x00,
    o,
    0x00,
    0x00, // orientation, SHORT, 1, value
    0x00,
    0x00,
    0x00,
    0x00, // no next IFD
  ]);
}

const EXIF = ascii("Exif\0\0");
const ICC = ascii("ICC_PROFILE\0");

/** A JPEG without its metadata, or null when it does not read as a JPEG. */
export function cleanJpeg(b: Uint8Array): Uint8Array<ArrayBuffer> | null {
  if (b.length < 4 || byteAt(b, 0) !== 0xff || byteAt(b, 1) !== 0xd8)
    return null;
  const kept: Uint8Array[] = [b.subarray(0, 2)];
  let orientation = 1;
  let at = 2;
  let afterApp0 = 1; // where an orientation-only EXIF goes: after SOI, or after APP0 when there is one
  for (;;) {
    while (
      at < b.length &&
      byteAt(b, at) === 0xff &&
      byteAt(b, at + 1) === 0xff
    )
      at++; // fill bytes
    if (at + 1 >= b.length || byteAt(b, at) !== 0xff) return null;
    const marker = byteAt(b, at + 1);
    if (marker === 0xd9) {
      kept.push(b.subarray(at, at + 2));
      break;
    }
    if (marker === 0x01 || (marker >= 0xd0 && marker <= 0xd7)) {
      kept.push(b.subarray(at, at + 2));
      at += 2;
      continue;
    }
    if (at + 4 > b.length) return null;
    const len = (byteAt(b, at + 2) << 8) | byteAt(b, at + 3);
    if (len < 2 || at + 2 + len > b.length) return null;
    const seg = b.subarray(at, at + 2 + len);
    const body = at + 4;
    let keep: boolean;
    if (marker === 0xe1) {
      if (startsWith(b, body, EXIF))
        orientation = tiffOrientation(b.subarray(body + 6, at + 2 + len));
      keep = false;
    } else if (marker === 0xe2) keep = startsWith(b, body, ICC);
    else if (marker === 0xe0 || marker === 0xee) keep = true;
    else if (marker >= 0xe0 && marker <= 0xef) keep = false;
    else keep = marker !== 0xfe;
    if (keep) {
      kept.push(seg);
      if (marker === 0xe0 && kept.length === 2) afterApp0 = 2;
    }
    at += 2 + len;
    if (marker === 0xda) {
      // Entropy-coded data to the next marker that is not stuffing (FF 00), a restart or fill.
      const start = at;
      while (
        at + 1 < b.length &&
        !(
          byteAt(b, at) === 0xff &&
          byteAt(b, at + 1) !== 0x00 &&
          !(byteAt(b, at + 1) >= 0xd0 && byteAt(b, at + 1) <= 0xd7) &&
          byteAt(b, at + 1) !== 0xff
        )
      )
        at++;
      if (at + 1 >= b.length) return null;
      kept.push(b.subarray(start, at));
    }
  }
  if (orientation !== 1) {
    const tiff = tiffWithOrientation(orientation);
    const len = 2 + EXIF.length + tiff.length;
    kept.splice(
      afterApp0,
      0,
      concat([new Uint8Array([0xff, 0xe1, len >> 8, len & 0xff]), EXIF, tiff]),
    );
  }
  return concat(kept);
}

const PNG_SIGNATURE = new Uint8Array([
  0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a,
]);
const DROPPED_CHUNKS = new Set(["tEXt", "zTXt", "iTXt", "eXIf", "tIME"]);

let crcTable: Uint32Array | null = null;
/** CRC-32 as PNG uses it. */
export function crc32(bytes: Uint8Array): number {
  if (!crcTable) {
    crcTable = new Uint32Array(256);
    for (let n = 0; n < 256; n++) {
      let c = n;
      for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
      crcTable[n] = c >>> 0;
    }
  }
  let c = 0xffffffff;
  for (const x of bytes) c = (crcTable[(c ^ x) & 0xff] ?? 0) ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type: string, data: Uint8Array): Uint8Array {
  const td = concat([ascii(type), data]);
  const crc = crc32(td);
  const n = data.length;
  return concat([
    new Uint8Array([n >>> 24, (n >>> 16) & 0xff, (n >>> 8) & 0xff, n & 0xff]),
    td,
    new Uint8Array([
      crc >>> 24,
      (crc >>> 16) & 0xff,
      (crc >>> 8) & 0xff,
      crc & 0xff,
    ]),
  ]);
}

/** A PNG without its text, time and EXIF chunks, or null when it does not read as a PNG. */
export function cleanPng(b: Uint8Array): Uint8Array<ArrayBuffer> | null {
  if (!startsWith(b, 0, PNG_SIGNATURE)) return null;
  const kept: Uint8Array[] = [b.subarray(0, 8)];
  let orientation = 1;
  let at = 8;
  for (;;) {
    if (at + 12 > b.length) return null;
    const n =
      ((byteAt(b, at) << 24) |
        (byteAt(b, at + 1) << 16) |
        (byteAt(b, at + 2) << 8) |
        byteAt(b, at + 3)) >>>
      0;
    if (at + 12 + n > b.length) return null;
    const type = String.fromCharCode(...b.subarray(at + 4, at + 8));
    if (type === "eXIf")
      orientation = tiffOrientation(b.subarray(at + 8, at + 8 + n));
    if (!DROPPED_CHUNKS.has(type)) {
      // An orientation goes before the image data, as the PNG specification asks of eXIf.
      if (type === "IDAT" && orientation !== 1) {
        kept.push(chunk("eXIf", tiffWithOrientation(orientation)));
        orientation = 1;
      }
      kept.push(b.subarray(at, at + 12 + n));
    }
    at += 12 + n;
    if (type === "IEND") break;
  }
  return concat(kept);
}

/** The photo's bytes without metadata, by its type; null when it does not read as that type. */
export function cleanPhoto(
  bytes: Uint8Array,
  type: string,
): Uint8Array<ArrayBuffer> | null {
  if (type === "image/jpeg") return cleanJpeg(bytes);
  if (type === "image/png") return cleanPng(bytes);
  return null;
}
