<template>
  <!-- Native dialog: showModal/close carry open state, Esc closes, and the
       Tailwind `open:` variant drives visibility over FlyonUI's .modal. -->
  <dialog
    ref="dialogElement"
    class="modal modal-middle open:opacity-100 open:pointer-events-auto"
    role="dialog"
    aria-modal="true"
    :aria-labelledby="titleId"
    @close="keepCart"
  >
    <div class="modal-content max-w-md">
      <div class="modal-header">
        <h3 :id="titleId" class="modal-title flex items-center gap-2 text-lg">
          <span class="icon-[tabler--alert-triangle] size-5 text-warning"></span>
          {{ $t('portal.cart.unitConflictTitle') }}
        </h3>
      </div>

      <div class="modal-body">
        <p class="text-sm leading-relaxed text-base-content/75">
          {{
            $t('portal.cart.unitConflictDescription', {
              name: conflict?.name ?? '',
            })
          }}
        </p>
      </div>

      <div class="modal-footer">
        <button type="button" class="btn btn-text btn-sm" @click="keepCart">
          {{ $t('portal.cart.unitConflictKeep') }}
        </button>
        <button type="button" class="btn btn-primary btn-sm" @click="replaceCartAndAdd">
          <span class="icon-[tabler--shopping-cart-plus] size-4"></span>
          {{ $t('portal.cart.unitConflictReplace') }}
        </button>
      </div>
    </div>
  </dialog>
</template>

<script setup lang="ts">
import { useCartAdd } from '~/composables/useCartAdd'

defineOptions({ name: 'PortalCartUnitConflict' })

const titleId = useId()
const { conflict, keepCart, replaceCartAndAdd } = useCartAdd()
const dialogElement = ref<HTMLDialogElement | null>(null)

// The composable only flips shared state; the element follows it both ways.
// dialog.close() re-fires @close, whose handler is idempotent.
watch(conflict, (product) => {
  const dialog = dialogElement.value
  if (!dialog) return
  if (product && !dialog.open) dialog.showModal()
  if (!product && dialog.open) dialog.close()
})
</script>

<style scoped>
dialog::backdrop {
  background: rgb(0 0 0 / 0.5);
}
</style>
