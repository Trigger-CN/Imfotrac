<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';

const props = defineProps<{
  title: string;
  src: string;
  busy?: boolean;
  error?: string;
}>();

const viewport = ref<HTMLElement>();
const zoom = ref(1);
const width = ref(0);
const height = ref(0);
const naturalWidth = ref(0);
const naturalHeight = ref(0);
const imageSize = computed(() => {
  const fit = Math.min(
    width.value / (naturalWidth.value || 1),
    height.value / (naturalHeight.value || 1),
    1,
  );
  return {
    width: `${naturalWidth.value * fit * zoom.value}px`,
    height: `${naturalHeight.value * fit * zoom.value}px`,
  };
});

let observer: ResizeObserver | undefined;
let pointer: {
  id: number;
  x: number;
  y: number;
  left: number;
  top: number;
} | null = null;

function loaded(event: Event) {
  const image = event.target as HTMLImageElement;
  naturalWidth.value = image.naturalWidth;
  naturalHeight.value = image.naturalHeight;
}

function beginPan(event: PointerEvent) {
  if (event.button !== 0) return;
  const element = event.currentTarget as HTMLElement;
  element.setPointerCapture(event.pointerId);
  pointer = {
    id: event.pointerId,
    x: event.clientX,
    y: event.clientY,
    left: element.scrollLeft,
    top: element.scrollTop,
  };
  event.preventDefault();
}

function pan(event: PointerEvent) {
  if (!pointer || pointer.id !== event.pointerId) return;
  const element = event.currentTarget as HTMLElement;
  element.scrollLeft = pointer.left - event.clientX + pointer.x;
  element.scrollTop = pointer.top - event.clientY + pointer.y;
}

function reset() {
  zoom.value = 1;
  viewport.value?.scrollTo(0, 0);
}

watch(() => props.src, src => {
  if (!src) reset();
});

onMounted(() => {
  observer = new ResizeObserver(([entry]) => {
    width.value = Math.max(1, entry.contentRect.width - 24);
    height.value = Math.max(1, entry.contentRect.height - 24);
  });
  if (viewport.value) observer.observe(viewport.value);
});

onUnmounted(() => observer?.disconnect());
</script>

<template>
  <section class="preview-pane" :aria-label="title">
    <header class="preview-pane-header">
      <strong>{{ title }}</strong>
      <label>
        缩放
        <input
          v-model.number="zoom"
          type="range"
          min="0.5"
          max="4"
          step="0.1"
          :aria-label="`${title}缩放`"
        >
      </label>
      <button class="text-button" @click="reset">适应</button>
    </header>
    <div
      ref="viewport"
      class="preview-pane-viewport checker"
      @pointerdown="beginPan"
      @pointermove="pan"
      @pointerup="pointer = null"
      @pointercancel="pointer = null"
      @lostpointercapture="pointer = null"
    >
      <div v-if="src" class="preview-image-space">
        <img
          :src="src"
          :alt="title"
          :style="imageSize"
          draggable="false"
          @load="loaded"
        >
      </div>
      <div v-else class="preview-empty">
        <div class="empty-symbol">◈</div>
        <p>{{ error || (busy ? '正在生成预览…' : '打开图片后在此预览') }}</p>
      </div>
    </div>
    <div v-if="busy" class="preview-loading" role="status">正在更新…</div>
  </section>
</template>
