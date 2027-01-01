<template>
  <!-- FlyonUI end drawer. Open/close state is owned by the library through
       data-overlay; Vue only renders the reactive cart contents. -->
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
        <div v-if="cart.isEmpty" class="flex h-full flex-col items-center justify-center gap-3 text-center">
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
                  class="btn btn-xs join-item"
                  :aria-label="$t('portal.cart.decrease', { name: line.name })"
                  @click="cart.decrement(line.product_id)"
                >
                  <span class="icon-[tabler--minus] size-3.5"></span>
                </button>
                <span
                  class="btn btn-xs join-item pointer-events-none min-w-9"
                  aria-live="polite"
                >
                  {{ line.quantity }}
                </span>
                <button
                  type="button"
                  class="btn btn-xs join-item"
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
                class="btn btn-ghost btn-circle btn-xs text-error"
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
          <p class="text-xs leading-relaxed text-base-content/55">
            {{ $t('portal.cart.priceNote') }}
          </p>

          <fieldset>
            <legend class="label-text mb-1.5 text-xs font-medium">
              {{ $t('portal.cart.paymentLabel') }}
            </legend>
            <div class="grid grid-cols-2 gap-2">
              <label class="label cursor-pointer justify-start gap-2 rounded-field border border-base-content/15 px-3 py-2">
                <input
                  v-model="paymentMethod"
                  type="radio"
                  name="portal-payment-method"
                  value="upfront"
                  class="radio radio-primary radio-sm"
                >
                <span class="text-sm">{{ $t('portal.cart.payment.upfront') }}</span>
              </label>
              <label class="label cursor-pointer justify-start gap-2 rounded-field border border-base-content/15 px-3 py-2">
                <input
                  v-model="paymentMethod"
                  type="radio"
                  name="portal-payment-method"
                  value="mutual_credit"
                  class="radio radio-primary radio-sm"
                >
                <span class="text-sm">{{ $t('portal.cart.payment.mutualCredit') }}</span>
              </label>
            </div>
          </fieldset>

          <div v-if="checkoutError" class="alert alert-error alert-sm" role="alert">
            <span class="icon-[tabler--alert-circle] size-4 shrink-0"></span>
            <span class="text-xs">{{ checkoutError }}</span>
          </div>

          <button
            type="button"
            class="btn btn-primary btn-block"
            :disabled="submitting"
            @click="checkout"
          >
            <span v-if="submitting" class="loading loading-spinner loading-sm" aria-hidden="true"></span>
            {{ checkoutLabel }}
          </button>
        </div>
      </div>

      <!-- Client-only fallback while the persisted cart hydrates. -->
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
import { useApi } from '~/composables/useApi'
import { useFormatters } from '~/composables/useFormatters'
import { useToast } from '~/composables/useToast'
import { useCartStore } from '~/stores/cart'
import { useAuthStore } from '~/stores/auth'
import type { PortalOrderPlacement, PortalPaymentMethodInput } from '~/types/domain'
import { isMembershipRequiredError } from '~/utils/portal-error'
import { buildOrderPayload } from '~/utils/portal-order'
import { unitLabelKey } from '~/utils/catalog'

defineOptions({ name: 'PortalCartDrawer' })

const DRAWER_ID = 'portal-cart-drawer'
const titleId = `${DRAWER_ID}-title`

const cart = useCartStore()
const auth = useAuthStore()
const api = useApi()
const toast = useToast()
const localePath = useLocalePath()
const route = useRoute()
const { t } = useI18n()
const { formatCents } = useFormatters()

const paymentMethod = ref<PortalPaymentMethodInput>('upfront')
const submitting = ref(false)
const checkoutError = ref('')

const checkoutLabel = computed(() =>
  auth.isAuthenticated ? t('portal.cart.checkout') : t('portal.cart.loginToCheckout'),
)

function closeDrawer() {
  if (!import.meta.client || !window.HSOverlay) return
  const element = document.getElementById(DRAWER_ID)
  if (element?.classList.contains('open')) {
    window.HSOverlay.close(element)
  }
}

// The drawer lives in the persistent portal layout, so it must close on every
// route change, including the navigation after a successful checkout.
watch(
  () => route.fullPath,
  () => closeDrawer(),
)

async function checkout() {
  checkoutError.value = ''
  if (cart.isEmpty || submitting.value) return

  // The cart is usable anonymously; only placing the order needs a member.
  if (!auth.isAuthenticated) {
    auth.setReturnUrl(route.fullPath)
    closeDrawer()
    await navigateTo(localePath('/auth/login'))
    return
  }

  submitting.value = true
  try {
    const payload = buildOrderPayload(cart.lines, paymentMethod.value)
    const placement = await api.post<PortalOrderPlacement>('/portal/orders', {
      body: payload,
    })

    cart.clear()
    paymentMethod.value = 'upfront'
    toast.success(t('portal.cart.orderPlaced'))
    closeDrawer()
    await navigateTo(localePath(`/portal/orders/${placement.order.id}`))
  } catch (error) {
    let message: string
    if (isMembershipRequiredError(error)) {
      message = t('portal.membership.checkoutBlocked')
    } else {
      const normalized = error as {
        data?: { error?: { message?: string } }
        message?: string
      }
      message =
        normalized.data?.error?.message ||
        normalized.message ||
        t('portal.cart.checkoutError')
    }
    checkoutError.value = message
    toast.error(message)
  } finally {
    submitting.value = false
  }
}
</script>
