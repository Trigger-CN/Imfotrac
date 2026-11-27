<script setup lang="ts">
import { computed, ref } from 'vue';
import { size, type Asset, type JobResult } from '../types';
const props=defineProps<{assets:Asset[];activeId:string;selected:Set<string>;results:Record<string,JobResult>}>();
defineEmits<{active:[id:string];toggle:[id:string]}>();
const scroll=ref(0);
const start=computed(()=>Math.max(0,Math.floor(scroll.value/82)-5));
const rows=computed(()=>props.assets.slice(start.value,start.value+40));
const labels={succeeded:'完成',skipped:'跳过',failed:'失败',cancelled:'取消'};
</script>
<template>
  <div class="asset-scroll" @scroll="scroll=($event.target as HTMLElement).scrollTop">
    <div :style="{height:`${assets.length*82}px`,position:'relative'}">
      <div v-for="(asset,index) in rows" :key="asset.id" class="asset-row" :class="{active:activeId===asset.id}" :style="{top:`${(start+index)*82}px`}" @click="$emit('active',asset.id)">
        <input type="checkbox" :checked="selected.has(asset.id)" :aria-label="`选择 ${asset.name}`" @click.stop @change="$emit('toggle',asset.id)">
        <div class="file-icon">{{asset.format?.toUpperCase()??'?'}}</div>
        <div class="asset-info"><strong :title="asset.display_path">{{asset.name}}</strong><small>{{asset.width}} × {{asset.height}} · {{size(asset.bytes)}}</small><span v-if="results[asset.id]" class="job-state" :class="results[asset.id].status" :title="results[asset.id].message??''">{{labels[results[asset.id].status]}} {{results[asset.id].output_bytes?size(results[asset.id].output_bytes):results[asset.id].message}}</span><small v-else-if="asset.error" class="danger" :title="asset.error">{{asset.error}}</small></div>
      </div>
    </div>
  </div>
</template>
