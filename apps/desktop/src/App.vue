<script setup lang="ts">
import { computed } from 'vue';
import { useWorkspace } from './composables/useWorkspace';
import AssetList from './components/AssetList.vue';
import ComparePreview from './components/ComparePreview.vue';
import ConversionSettings from './components/ConversionSettings.vue';

const w = useWorkspace();
const {
  assets, selected, activeId, active, spec, recursive, scanning, running,
  output, conflict, error, search, exact, visible, results, summary,
  capabilities, previewBusy, previewError, originalUrl, convertedUrl, previewMeta,
} = w;
const completed = computed(() => Object.keys(results).length);
</script>

<template>
  <div class="app-shell">
    <header class="app-header">
      <div class="brand">
        <div class="brand-icon">◈</div>
        <div>
          <h1 title="Trigger`s Image Form Transformer Client">Imfotrac<span>STUDIO</span></h1>
          <p>批量转换，更轻一点</p>
        </div>
      </div>
      <nav>
        <button :disabled="scanning" @click="w.open(false)">＋ 打开图片</button>
        <button :disabled="scanning" @click="w.open(true)">▱ 打开文件夹</button>
        <label class="check-label">
          <input v-model="recursive" type="checkbox">包含子目录
        </label>
      </nav>
      <span class="local-badge">● LOCAL & PRIVATE</span>
    </header>
    <div v-if="error" class="error-banner" role="alert">
      {{ error }}
      <button @click="error = ''">关闭</button>
    </div>
    <main class="workspace">
      <aside class="library-panel">
        <div class="section-heading">
          <span>01 / LIBRARY</span>
          <h2>图片列表 <small>{{ assets.length }}</small></h2>
        </div>
        <input v-model="search" class="search" placeholder="搜索文件名称…" aria-label="搜索图片">
        <div class="list-actions">
          <button class="text-button" @click="w.all">
            {{ selected.size === assets.length && assets.length ? '取消全选' : '选择全部' }}
          </button>
          <span>已选 {{ selected.size }}</span>
        </div>
        <AssetList
          v-if="assets.length"
          :assets="visible"
          :active-id="activeId"
          :selected="selected"
          :results="results"
          @active="activeId = $event"
          @toggle="w.toggle"
        />
        <div v-else class="library-empty">
          <span>▧</span>
          <p>图片会出现在这里</p>
          <small>PNG · JPEG · WEBP</small>
        </div>
      </aside>
      <section class="preview-panel">
        <div class="preview-heading">
          <div>
            <span class="eyebrow">LIVE COMPARISON</span>
            <h2>{{ active?.name || '转换效果预览' }}</h2>
          </div>
          <label class="check-label">
            <input v-model="exact" type="checkbox">精确编码
          </label>
        </div>
        <ComparePreview
          :original="originalUrl"
          :converted="convertedUrl"
          :busy="previewBusy"
          :error="previewError"
          :exact="exact"
          :bytes="previewMeta?.output_bytes ?? null"
          :source-bytes="active?.bytes ?? 0"
        />
        <div class="preview-note">
          {{ previewError || '提示：小于 100 KB 的图片直接展示，不生成缩略图；大图使用预览代理。精确编码可查看真实输出大小。' }}
        </div>
      </section>
      <ConversionSettings
        :spec="spec"
        :capabilities="capabilities"
        :output="output"
        v-model:conflict="conflict"
        @output="w.pickOutput"
        @reset="w.resetOutput"
      />
    </main>
    <footer class="task-footer">
      <div>
        <strong>{{ running ? '正在转换' : scanning ? '正在扫描图片' : summary ? '批次完成' : '准备就绪' }}</strong>
        <span v-if="summary">成功 {{ summary.succeeded }} · 跳过 {{ summary.skipped }} · 失败 {{ summary.failed }} · 取消 {{ summary.cancelled }}</span>
        <span v-else>{{ running ? '本批次使用启动时的参数；修改设置仅影响下一批次。' : '源图保持不变，输出到独立目录。' }}</span>
      </div>
      <div v-if="running" class="batch-progress">
        <progress :value="completed" :max="selected.size || 1"></progress>
        <span>{{ completed }} / {{ selected.size }}</span>
      </div>
      <button v-if="running || scanning" @click="w.cancel">取消任务</button>
      <button class="primary-button" :disabled="!selected.size || running || scanning" @click="w.start">
        开始转换 <span>↗ {{ selected.size }}</span>
      </button>
    </footer>
  </div>
</template>
