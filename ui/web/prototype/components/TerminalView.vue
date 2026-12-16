<script setup lang="ts">
import { onMounted, onUnmounted, ref } from "vue"
import { Card, CardContent } from "@/components/ui/card"

defineProps<{ text: string; label: string }>()
const emit = defineEmits<{
  resize: [columns: number, rows: number]
  input: [event: KeyboardEvent]
  cell: [column: number, row: number]
}>()
const viewport = ref<HTMLElement>()
const sample = ref<HTMLElement>()
let observer: ResizeObserver | undefined

function dimensions() {
  const rectangle = sample.value?.getBoundingClientRect()
  if (!rectangle?.width || !rectangle.height) return
  return { width: rectangle.width / 10, height: rectangle.height }
}

function measure() {
  const cell = dimensions()
  const view = viewport.value
  if (cell && view?.clientWidth && view.clientHeight) {
    emit("resize", Math.floor(view.clientWidth / cell.width), Math.floor(view.clientHeight / cell.height))
  }
}

function locate(event: MouseEvent) {
  const cell = dimensions()
  const view = viewport.value
  if (!cell || !view || !window.getSelection()?.isCollapsed) return
  const box = view.getBoundingClientRect()
  emit("cell", Math.floor((event.clientX - box.left + view.scrollLeft) / cell.width),
    Math.floor((event.clientY - box.top + view.scrollTop) / cell.height))
}

function focus() { viewport.value?.focus({ preventScroll: true }) }
defineExpose({ focus })
onMounted(() => {
  observer = new ResizeObserver(measure)
  if (viewport.value) observer.observe(viewport.value)
  if (sample.value) observer.observe(sample.value)
  measure()
  focus()
})
onUnmounted(() => observer?.disconnect())
</script>

<template>
  <Card class="min-h-0 flex-1 gap-0 overflow-hidden py-0">
    <CardContent class="relative flex min-h-0 flex-1 p-3 font-mono text-sm leading-5 tabular-nums sm:p-5 sm:text-base sm:leading-6">
      <span ref="sample" class="invisible absolute whitespace-pre" aria-hidden="true">0000000000</span>
      <pre
        ref="viewport"
        tabindex="0"
        role="region"
        :aria-label="label"
        class="min-h-0 min-w-0 flex-1 overflow-auto rounded-sm font-mono whitespace-pre outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-4 focus-visible:ring-offset-card"
        @keydown="emit('input', $event)"
        @click="locate"
      >{{ text }}</pre>
    </CardContent>
  </Card>
</template>
