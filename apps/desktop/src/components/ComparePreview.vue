<script setup lang="ts">
import PreviewPane from './PreviewPane.vue';
import { size } from '../types';

defineProps<{
  original: string;
  converted: string;
  busy: boolean;
  error: string;
  exact: boolean;
  bytes: number | null;
  sourceBytes: number;
}>();
</script>

<template>
  <div class="preview-tools">
    <span class="badge">
      {{ exact ? '精确编码 · 小图直显 / 大图最长 2400px' : '快速预览 · 小图直显 / 大图代理 1200px' }}
    </span>
  </div>
  <div class="compare-stage">
    <PreviewPane
      title="原图"
      :src="original"
      :busy="busy && !original"
      :error="error"
    />
    <PreviewPane
      title="转换结果"
      :src="converted"
      :busy="busy"
      :error="error"
    />
  </div>
  <div class="preview-caption">
    <span>左右区域独立缩放、滚动与拖动 · 棋盘格表示透明</span>
    <strong v-if="bytes !== null && !busy && !error">
      {{ size(sourceBytes) }} → {{ size(bytes) }}
      <span :class="bytes < sourceBytes ? 'positive' : 'danger'">
        {{ sourceBytes ? ((1 - bytes / sourceBytes) * 100).toFixed(1) : '0' }}%
      </span>
    </strong>
    <span v-else>
      {{ busy ? '正在更新转换结果' : '快速预览不估算最终大小' }}
    </span>
  </div>
</template>
