<template>
  <div
    class="inline-flex items-center gap-0.5 rounded-field border border-base-content/15 bg-base-100 p-0.5"
    role="group"
    :aria-label="groupLabel"
  >
    <button
      type="button"
      class="btn btn-ghost btn-circle"
      :class="buttonSizeClass"
      :aria-label="decreaseLabel"
      :disabled="decreaseDisabled"
      @click="emit('decrease')"
    >
      <span class="icon-[tabler--minus]" :class="iconSizeClass" aria-hidden="true"></span>
    </button>

    <span
      class="min-w-8 text-center text-sm font-bold tabular-nums text-base-content"
      aria-live="polite"
    >
      {{ quantity }}
    </span>

    <button
      type="button"
      class="btn btn-ghost btn-circle"
      :class="buttonSizeClass"
      :aria-label="increaseLabel"
      @click="emit('increase')"
    >
      <span class="icon-[tabler--plus]" :class="iconSizeClass" aria-hidden="true"></span>
    </button>
  </div>
</template>

<script setup lang="ts">
/**
 * Compact quantity control shared by the product detail and cart surfaces.
 * The parent owns the value and the cart semantics: in the cart, decreasing
 * past one removes the line, so the minus button stays enabled there.
 */
const props = withDefaults(
  defineProps<{
    quantity: number
    decreaseLabel: string
    increaseLabel: string
    groupLabel?: string
    decreaseDisabled?: boolean
    size?: 'sm' | 'md'
  }>(),
  {
    groupLabel: undefined,
    decreaseDisabled: false,
    size: 'sm',
  },
)

const emit = defineEmits<{
  decrease: []
  increase: []
}>()

const buttonSizeClass = computed(() => (props.size === 'md' ? 'btn-md' : 'btn-sm'))
const iconSizeClass = computed(() => (props.size === 'md' ? 'size-5' : 'size-4'))
</script>
