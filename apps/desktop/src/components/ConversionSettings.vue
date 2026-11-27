<script setup lang="ts">
import { computed } from 'vue';
import type { Spec, Capability } from '../types';

const props = defineProps<{ spec: Spec; capabilities: Capability[]; output: string; conflict: string }>();
const emit = defineEmits<{ output: []; reset: []; 'update:conflict': [value: string] }>();
const lossyAvailable = computed(() => props.capabilities.some(c => c.format === 'png-lossy' && c.available));
const resize = computed({
  get: () => props.spec.fit !== null,
  set: value => { props.spec.fit = value ? [1920, 1080] : null; },
});
const width = computed({
  get: () => props.spec.fit?.[0] ?? 1920,
  set: value => { props.spec.fit = [value, height.value]; },
});
const height = computed({
  get: () => props.spec.fit?.[1] ?? 1080,
  set: value => { props.spec.fit = [width.value, value]; },
});
const background = computed({
  get: () => `#${props.spec.background.map(value => value.toString(16).padStart(2, '0')).join('')}`,
  set: hex => {
    props.spec.background = [parseInt(hex.slice(1, 3), 16), parseInt(hex.slice(3, 5), 16), parseInt(hex.slice(5, 7), 16)];
  },
});
</script>

<template>
  <aside class="settings-panel">
    <div class="section-heading"><span>02 / OUTPUT</span><h2>转换设置</h2></div>
    <label class="field-label">目标格式</label>
    <div class="format-picker">
      <button v-for="format in ['webp', 'png', 'jpeg'] as const" :key="format"
        :class="{ chosen: spec.format === format }" @click="spec.format = format">
        {{ format.toUpperCase() }}
      </button>
    </div>
    <template v-if="spec.format === 'png'">
      <label class="field-label">PNG 压缩模式</label>
      <select v-model="spec.png_mode">
        <option value="standard">标准编码</option>
        <option value="lossless">无损优化 · oxipng</option>
        <option value="lossy" :disabled="!lossyAvailable">有损量化 · pngquant{{ lossyAvailable ? '' : '（未安装）' }}</option>
      </select>
      <p class="hint">{{ spec.png_mode === 'lossless' ? '优化文件结构，保留像素。' : '有损量化减少颜色数量，请检查细节。' }}</p>
      <template v-if="spec.png_mode === 'lossy'">
        <label class="field-label">质量区间</label>
        <div class="inline-fields">
          <input v-model.number="spec.png_min" type="number" min="0" :max="spec.png_max" aria-label="最低质量">
          <span>—</span>
          <input v-model.number="spec.png_max" type="number" :min="spec.png_min" max="100" aria-label="最高质量">
        </div>
        <label class="field-label">编码速度 {{ spec.png_speed }}</label>
        <input v-model.number="spec.png_speed" type="range" min="1" max="10">
        <label class="check-label"><input v-model="spec.png_post_optimize" type="checkbox">量化后再无损优化</label>
      </template>
    </template>
    <template v-else>
      <label v-if="spec.format === 'webp'" class="check-label"><input v-model="spec.webp_lossless" type="checkbox">WebP 无损编码</label>
      <template v-if="spec.format === 'jpeg' || !spec.webp_lossless">
        <label class="field-label">图像质量 <strong>{{ spec.quality }}</strong></label>
        <input v-model.number="spec.quality" type="range" min="1" max="100">
        <div class="range-labels"><span>更小体积</span><span>更高质量</span></div>
      </template>
    </template>
    <div class="setting-divider"></div>
    <label class="check-label"><input v-model="resize" type="checkbox">限制输出尺寸</label>
    <div v-if="resize" class="inline-fields">
      <input v-model.number="width" type="number" min="1" aria-label="宽度"><span>×</span>
      <input v-model.number="height" type="number" min="1" aria-label="高度">
    </div>
    <p class="hint">等比缩放，不裁剪，不放大。</p>
    <label v-if="spec.format === 'jpeg'" class="field-label">透明区域背景 <input v-model="background" type="color"></label>
    <div class="setting-divider"></div>
    <label class="field-label">输出位置</label>
    <button class="output-button" @click="emit('output')">▱ {{ output || '源目录 / converted' }} <span>更改</span></button>
    <button v-if="output" class="text-button" @click="emit('reset')">恢复默认位置</button>
    <label class="field-label">文件冲突</label>
    <select :value="conflict" @change="emit('update:conflict', ($event.target as HTMLSelectElement).value)">
      <option value="rename">自动重命名（推荐）</option>
      <option value="skip">跳过已有文件</option>
      <option value="overwrite">覆盖非源输出文件</option>
    </select>
    <div class="notice">⌁ 本地处理，不上传图片<br>默认删除 EXIF / GPS 等元数据</div>
  </aside>
</template>
