import type { PreviewResponse } from '../types';

export function decodePreview(buffer: ArrayBuffer): { metadata: PreviewResponse; original: Blob; converted: Blob } {
  if (buffer.byteLength < 4) throw new Error('预览响应不完整');
  const length = new DataView(buffer).getUint32(0, true);
  const start = 4 + length;
  if (start > buffer.byteLength) throw new Error('预览元数据不完整');
  const metadata: PreviewResponse = JSON.parse(new TextDecoder().decode(new Uint8Array(buffer, 4, length)));
  const split = start + metadata.original_length;
  if (!Number.isSafeInteger(metadata.original_length) || metadata.original_length <= 0 || split >= buffer.byteLength) {
    throw new Error('预览图片数据不完整');
  }
  const types = ['image/png', 'image/jpeg', 'image/webp'];
  if (!types.includes(metadata.original_mime) || !types.includes(metadata.converted_mime)) {
    throw new Error('预览图片格式无效');
  }
  return {
    metadata,
    original: new Blob([buffer.slice(start, split)], { type: metadata.original_mime }),
    converted: new Blob([buffer.slice(split)], { type: metadata.converted_mime }),
  };
}
