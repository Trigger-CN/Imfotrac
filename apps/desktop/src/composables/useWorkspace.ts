import { computed, onMounted, onUnmounted, reactive, ref, watch } from 'vue';
import { invoke, isTauri } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { defaultSpec, type Asset, type Capability, type JobResult, type PreviewResponse, type Summary } from '../types';
import { decodePreview } from './previewTransport';

export function useWorkspace() {
  const assets = ref<Asset[]>([]), selected = ref(new Set<string>()), activeId = ref('');
  const spec = reactive(defaultSpec());
  const recursive = ref(true), scanning = ref(false), running = ref(false), output = ref('');
  const conflict = ref('rename'), error = ref(''), search = ref(''), exact = ref(false);
  const results = reactive<Record<string,JobResult>>({}), summary = ref<Summary|null>(null);
  const capabilities = ref<Capability[]>([]), previewBusy = ref(false), previewError = ref('');
  const originalUrl = ref(''), convertedUrl = ref(''), previewMeta = ref<PreviewResponse|null>(null);
  const active = computed(() => assets.value.find(a => a.id === activeId.value));
  const visible = computed(() => assets.value.filter(a => a.name.toLowerCase().includes(search.value.toLowerCase())));
  const listeners: UnlistenFn[] = [];
  let revision = 0, timer: ReturnType<typeof setTimeout>|undefined;
  function failure(e: unknown) { error.value = String(e); }
  function toggle(id: string) { const next = new Set(selected.value); next.has(id) ? next.delete(id) : next.add(id); selected.value = next; }
  function all() { selected.value = selected.value.size === assets.value.length ? new Set() : new Set(assets.value.map(a => a.id)); }
  async function open(directory: boolean) {
    if (!isTauri()) { error.value = '文件操作需要桌面程序，请运行 npm run tauri dev；浏览器仅用于界面开发。'; return; }
    error.value = '';
    try { await invoke('choose_inputs',{directory,recursive:recursive.value}); } catch(e) { failure(e); }
  }
  async function pickOutput() { try { const path = await invoke<string|null>('choose_output'); if(path) output.value = path; } catch(e) { failure(e); } }
  async function resetOutput() { await invoke('clear_output'); output.value = ''; }
  function options() { return { spec:JSON.parse(JSON.stringify(spec)), conflict:conflict.value, output:null, only_if_smaller:false, jobs:2, memory_limit_mib:512 }; }
  async function start() {
    error.value = ''; summary.value = null;
    try {
      const ids = [...selected.value];
      const frozenOptions=options();
      await invoke('plan_batch',{ids,options:frozenOptions});
      if (conflict.value === 'overwrite' && !await invoke<boolean>('confirm_overwrite')) return;
      Object.keys(results).forEach(key => delete results[key]);
      running.value = true;
      await invoke('start_batch',{ids,options:frozenOptions});
    } catch(e) { running.value = false; failure(e); }
  }
  async function cancel() { await invoke(running.value ? 'cancel_batch':'cancel_scan'); }
  function clearPreview() { for(const url of [originalUrl.value,convertedUrl.value]) if(url) URL.revokeObjectURL(url); originalUrl.value=''; convertedUrl.value=''; previewMeta.value=null; }
  async function updatePreview(request: number) {
    if(!active.value || !isTauri()) { previewBusy.value=false; return; }
    previewError.value='';
    try {
      const buffer=await invoke<ArrayBuffer>('request_preview',{id:active.value.id,spec:JSON.parse(JSON.stringify(spec)),exact:exact.value,revision:request});
      if(request!==revision) return;
      const result=decodePreview(buffer);
      clearPreview();
      originalUrl.value=URL.createObjectURL(result.original);
      convertedUrl.value=URL.createObjectURL(result.converted);
      previewMeta.value=result.metadata;
    } catch(e) { if(request===revision) previewError.value=String(e); }
    finally { if(request===revision) previewBusy.value=false; }
  }
  watch([activeId,spec,exact],(_value, previous) => {
    const request=++revision;
    clearTimeout(timer);
    const changed=activeId.value!==previous?.[0];
    if(changed) clearPreview();
    previewMeta.value=null; previewError.value=''; previewBusy.value=!!active.value && isTauri();
    timer=setTimeout(() => updatePreview(request),changed ? 0 : 120);
  },{deep:true});
  onMounted(async () => {
    if(!isTauri()) return;
    capabilities.value=await invoke('capabilities');
    listeners.push(await listen('scan-started',() => { scanning.value=true; }));
    listeners.push(await listen<Asset>('scan-item',({payload}) => {
      scanning.value=true;
      if(!assets.value.some(a=>a.id===payload.id)) { assets.value.push(payload); selected.value.add(payload.id); }
      if(!activeId.value) activeId.value=payload.id;
    }));
    listeners.push(await listen<{issues:string[];cancelled:boolean}>('scan-finished',({payload}) => { scanning.value=false; if(payload.issues.length) error.value=payload.issues.join('\n'); }));
    listeners.push(await listen<JobResult>('job-result',({payload}) => { results[payload.asset_id]=payload; }));
    listeners.push(await listen<{summary?:Summary;error?:string}>('batch-finished',({payload}) => { running.value=false; summary.value=payload.summary??null; if(payload.error) error.value=payload.error; }));
  });
  onUnmounted(() => { revision++; clearTimeout(timer); clearPreview(); listeners.forEach(stop=>stop()); });
  return { assets,selected,activeId,active,spec,recursive,scanning,running,output,conflict,error,search,exact,visible,results,summary,capabilities,previewBusy,previewError,originalUrl,convertedUrl,previewMeta,toggle,all,open,pickOutput,resetOutput,start,cancel };
}
