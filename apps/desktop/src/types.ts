export type Format = 'png' | 'jpeg' | 'webp';
export interface Spec { format: Format; quality: number; png_mode: 'standard'|'lossless'|'lossy'; png_min: number; png_max: number; png_speed: number; png_post_optimize: boolean; webp_lossless: boolean; fit: [number,number]|null; background: [number,number,number] }
export interface Asset { id: string; name: string; display_path: string; format: Format|null; width: number; height: number; bytes: number; error: string|null }
export interface JobResult { asset_id: string; status: 'succeeded'|'skipped'|'failed'|'cancelled'; output: string|null; source_bytes: number; output_bytes: number; elapsed_ms: number; message: string|null }
export interface Summary { total: number; succeeded: number; skipped: number; failed: number; cancelled: number; elapsed_ms: number; source_bytes: number; output_bytes: number }
export interface PreviewResponse { original_length: number; original_mime: 'image/png'|'image/jpeg'|'image/webp'; converted_mime: 'image/png'|'image/jpeg'|'image/webp'; output_bytes: number|null; width: number; height: number; exact: boolean; revision: number }
export interface Capability { format: string; engine: string; available: boolean; reason: string|null }
export const defaultSpec = (): Spec => ({ format:'webp',quality:82,png_mode:'lossless',png_min:65,png_max:85,png_speed:3,png_post_optimize:false,webp_lossless:false,fit:null,background:[255,255,255] });
export function size(bytes: number) { return bytes < 1024 ? `${bytes} B` : bytes < 1048576 ? `${(bytes/1024).toFixed(1)} KB` : `${(bytes/1048576).toFixed(2)} MB`; }
