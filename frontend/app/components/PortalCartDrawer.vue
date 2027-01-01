<template>
  <!-- FlyonUI end drawer. The navbar indicator tile is the declarative
       data-overlay trigger; FlyonUI owns open/close state. -->
  <aside
    id="portal-cart-drawer"
    class="overlay overlay-open:translate-x-0 drawer drawer-end hidden"
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    :aria-labelledby="titleId"
  >
    <div class="drawer-header">
      <h3 :id="titleId" class="drawer-title flex items-center gap-2">
        <span class="icon-[tabler--shopping-cart] size-5 text-primary"></span>
        {{ $t('portal.cart.title') }}
      </h3>
      <button
        type="button"
        class="btn btn-text btn-circle btn-sm absolute end-3 top-3"
        :aria-label="$t('common.close')"
        data-overlay="#portal-cart-drawer"
      >
        <span class="icon-[tabler--x] size-5"></span>
      </button>
    </div>

    <ClientOnly>
      <div class="drawer-body">
        <div
          v-if="cart.isEmpty"
          class="flex h-full flex-col items-center justify-center gap-3 text-center"
        >
          <span class="icon-[tabler--shopping-cart-off] size-14 text-base-content/25"></span>
          <p class="text-base font-semibold">{{ $t('portal.cart.emptyTitle') }}</p>
          <p class="max-w-64 text-sm text-base-content/60">
            {{ $t('portal.cart.emptyDescription') }}
          </p>
          <NuxtLink
            :to="localePath('/portal/catalog')"
            class="btn btn-primary btn-sm mt-2"
            @click="closeDrawer"
          >
            {{ $t('portal.cart.browseCatalog') }}
          </NuxtLink>
        </div>

        <ul v-else class="divide-y divide-base-content/10">
          <li v-for="line in cart.lines" :key="line.product_id" class="flex gap-3 py-3">
            <div class="min-w-0 flex-1">
              <p class="truncate text-sm font-semibold text-base-content">{{ line.name }}</p>
              <p class="mt-0.5 text-xs text-base-content/55">
                {{ formatCents(line.unit_price_cents, true) }}
                <span aria-hidden="true">·</span>
                {{ $t(unitLabelKey(line.unit_of_measure)) }}
              </p>

              <div class="join mt-2">
                <button
                  type="button"
                  class="btn btn-outline btn-xs join-item"
                  :aria-label="$t('portal.cart.decrease', { name: line.name })"
                  @click="cart.decrement(line.product_id)"
                >
                  <span class="icon-[tabler--minus] size-3.5"></span>
                </button>
                <span
                  class="btn btn-outline btn-xs join-item pointer-events-none min-w-9"
                  aria-live="polite"
                >
                  {{ line.quantity }}
                </span>
                <button
                  type="button"
                  class="btn btn-outline btn-xs join-item"
                  :aria-label="$t('portal.cart.increase', { name: line.name })"
                  @click="cart.increment(line.product_id)"
                >
                  <span class="icon-[tabler--plus] size-3.5"></span>
                </button>
              </div>
            </div>

            <div class="flex shrink-0 flex-col items-end justify-between gap-2">
              <button
                type="button"
                class="btn btn-text btn-circle btn-xs text-error"
                :aria-label="$t('portal.cart.remove', { name: line.name })"
                @click="cart.removeLine(line.product_id)"
              >
                <span class="icon-[tabler--trash] size-4"></span>
              </button>
              <p class="text-sm font-bold text-base-content">
                {{ formatCents(line.unit_price_cents * line.quantity, true) }}
              </p>
            </div>
          </li>
        </ul>
      </div>

      <div v-if="!cart.isEmpty" class="drawer-footer">
        <div class="w-full space-y-3">
          <div class="flex items-center justify-between">
            <span class="text-sm text-base-content/70">{{ $t('portal.cart.subtotal') }}</span>
            <span class="text-lg font-bold text-primary">
              {{ formatCents(cart.subtotalCents, true) }}
            </span>
          </div>
          <NuxtLink
            :to="localePath('/portal/checkout')"
            class="btn btn-primary btn-block"
            @click="closeDrawer"
          >
            <span class="icon-[tabler--credit-card] size-5"></span>
            {{ $t('portal.cart.checkout') }}
          </NuxtLink>
          <NuxtLink
            :to="localePath('/portal/catalog')"
            class="btn btn-soft btn-secondary btn-block btn-sm"
            @click="closeDrawer"
          >
            {{ $t('portal.checkout.continueShopping') }}
          </NuxtLink>
        </div>
      </div>

      <template #fallback>
        <div class="drawer-body">
          <div class="flex h-full items-center justify-center">
            <span class="loading loading-spinner loading-md text-primary" aria-hidden="true"></span>
          </div>
        </div>
      </template>
    </ClientOnly>
  </aside>
</template>

<script setup lang="ts">
import { useCartStore } from '~/stores/cart'
import { unitLabelKey } from '~/utils/catalog'

defineOptions({ name: 'PortalCartDrawer' })

const DRAWER_ID = 'portal-cart-drawer'
const titleId = `${DRAWER_ID}-title`

const cart = useCartStore()
const localePath = useLocalePath()
const route = useRoute()
const { formatCents } = useFormatters()

function closeDrawer() {
  if (!import.meta.client || !window.HSOverlay) return
  const element = document.getElementById(DRAWER_ID)
  if (element?.classList.contains('open')) {
    window.HSOverlay.close(element)
  }
}

// The drawer lives in the persistent portal layout, so close it on navigation.
watch(
  () => route.fullPath,
  () => closeDrawer(),
)

// A hard load on an inner route can skip the router afterEach that runs
// FlyonUI autoInit; initialize this overlay the same way AdminSidebar does.
onMounted(() => {
  window.HSStaticMethods?.autoInit?.()
})
</script>
