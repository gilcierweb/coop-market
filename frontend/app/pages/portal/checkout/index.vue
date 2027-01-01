<template>
  <section class="space-y-6">
    <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-text btn-sm -ml-2">
      <span class="icon-[tabler--arrow-left] size-4"></span>
      {{ $t('portal.checkout.continueShopping') }}
    </NuxtLink>

    <header>
      <h1 class="text-2xl font-semibold text-base-content">{{ $t('portal.checkout.title') }}</h1>
      <p class="mt-1 text-sm text-base-content/65">{{ $t('portal.checkout.subtitle') }}</p>
    </header>

    <!-- The cart is persisted in localStorage, so its first client render can
         differ from the empty SSR state. ClientOnly removes that hydration
         mismatch; the fallback keeps the layout stable. -->
    <ClientOnly>
    <div
      v-if="membershipBlocked"
      class="rounded-box border border-warning/30 bg-warning/5 p-8 text-center sm:p-12"
    >
      <span class="icon-[tabler--users] mx-auto size-14 text-warning"></span>
      <h2 class="mt-3 text-lg font-semibold">{{ $t('portal.membership.title') }}</h2>
      <p class="mx-auto mt-2 max-w-lg text-sm text-base-content/65">
        {{ $t('portal.membership.description') }}
      </p>
      <div class="mt-5 flex flex-wrap justify-center gap-2">
        <NuxtLink :to="localePath('/portal/support')" class="btn btn-primary btn-sm">
          <span class="icon-[tabler--headset] size-4"></span>
          {{ $t('portal.membership.contactSupport') }}
        </NuxtLink>
        <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-text btn-sm">
          {{ $t('portal.cart.browseCatalog') }}
        </NuxtLink>
      </div>
    </div>

    <div
      v-else-if="cart.isEmpty"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center"
    >
      <span class="icon-[tabler--shopping-cart-off] mx-auto size-14 text-base-content/25"></span>
      <h2 class="mt-3 text-lg font-semibold">{{ $t('portal.cart.emptyTitle') }}</h2>
      <p class="mx-auto mt-2 max-w-md text-sm text-base-content/65">
        {{ $t('portal.cart.emptyDescription') }}
      </p>
      <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-primary btn-sm mt-5">
        {{ $t('portal.cart.browseCatalog') }}
      </NuxtLink>
    </div>

    <div v-else class="grid items-start gap-6 lg:grid-cols-[1fr_22rem]">
      <!-- Cart lines -->
      <div class="rounded-box border border-base-content/10 bg-base-100 shadow-sm">
        <h2 class="border-b border-base-content/10 px-5 py-4 text-base font-semibold">
          {{ $t('portal.checkout.itemsTitle') }}
        </h2>
        <ul class="divide-y divide-base-content/10 px-5">
          <li v-for="line in cart.lines" :key="line.product_id" class="flex gap-4 py-4">
            <div class="flex size-12 shrink-0 items-center justify-center rounded-box bg-base-200">
              <span class="icon-[tabler--package] size-6 text-base-content/40"></span>
            </div>

            <div class="min-w-0 flex-1">
              <p class="truncate text-sm font-semibold text-base-content">{{ line.name }}</p>
              <p class="mt-0.5 text-xs text-base-content/55">
                {{ formatCents(line.unit_price_cents, true) }}
                <span aria-hidden="true">·</span>
                {{ $t(unitLabelKey(line.unit_of_measure)) }}
              </p>

              <PortalQuantityStepper
                class="mt-2"
                :quantity="line.quantity"
                :decrease-label="$t('portal.cart.decrease', { name: line.name })"
                :increase-label="$t('portal.cart.increase', { name: line.name })"
                @decrease="cart.decrement(line.product_id)"
                @increase="cart.increment(line.product_id)"
              />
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

      <!-- Summary and payment -->
      <aside class="space-y-4 rounded-box border border-base-content/10 bg-base-100 p-5 shadow-sm lg:sticky lg:top-20">
        <h2 class="text-base font-semibold">{{ $t('portal.checkout.summaryTitle') }}</h2>

        <div class="flex items-center justify-between text-sm">
          <span class="text-base-content/70">{{ $t('portal.cart.subtotal') }}</span>
          <span class="text-xl font-bold text-primary">
            {{ formatCents(cart.subtotalCents, true) }}
          </span>
        </div>
        <p class="text-xs leading-relaxed text-base-content/55">{{ $t('portal.cart.priceNote') }}</p>

        <fieldset class="space-y-2">
          <legend class="label-text mb-1 text-base font-medium text-base-content">
            {{ $t('portal.cart.paymentLabel') }}
          </legend>
          <ul class="border-base-content/25 divide-base-content/25 rounded-box flex w-full flex-col border *:w-full *:cursor-pointer max-sm:divide-y sm:flex-row sm:divide-x">
            <li>
              <label class="flex cursor-pointer items-center gap-2 p-3">
                <input
                  v-model="paymentMethod"
                  type="radio"
                  name="portal-payment-method"
                  value="upfront"
                  class="radio radio-primary ms-3"
                >
                <span class="label-text text-base">{{ $t('portal.cart.payment.upfront') }}</span>
              </label>
            </li>
            <li>
              <label class="flex cursor-pointer items-center gap-2 p-3">
                <input
                  v-model="paymentMethod"
                  type="radio"
                  name="portal-payment-method"
                  value="mutual_credit"
                  class="radio radio-primary ms-3"
                >
                <span class="label-text text-base">{{ $t('portal.cart.payment.mutualCredit') }}</span>
              </label>
            </li>
            <li>
              <label class="flex cursor-pointer items-center gap-2 p-3">
                <input
                  v-model="paymentMethod"
                  type="radio"
                  name="portal-payment-method"
                  value="pix"
                  class="radio radio-primary ms-3"
                >
                <span class="label-text text-base">{{ $t('portal.cart.payment.pix') }}</span>
              </label>
            </li>
          </ul>
        </fieldset>
        <p v-if="paymentMethod === 'pix'" class="text-xs leading-relaxed text-base-content/60">
          {{ $t('portal.cart.payment.pixHint') }}
        </p>

        <div v-if="checkoutError" class="alert alert-error alert-sm" role="alert">
          <span class="icon-[tabler--alert-circle] size-4 shrink-0"></span>
          <span class="text-xs">{{ checkoutError }}</span>
        </div>

        <button
          type="button"
          class="btn btn-primary btn-block"
          :disabled="submitting"
          @click="submitOrder"
        >
          <span v-if="submitting" class="loading loading-spinner loading-sm" aria-hidden="true"></span>
          {{ $t('portal.cart.checkout') }}
        </button>

        <p class="flex items-start gap-1.5 text-[11px] leading-relaxed text-base-content/50">
          <span class="icon-[tabler--shield-check] mt-0.5 size-3.5 shrink-0"></span>
          {{ $t('portal.checkout.secureNote') }}
        </p>
      </aside>
    </div>

      <template #fallback>
        <div
          class="flex justify-center rounded-box border border-base-content/10 bg-base-100 p-16"
          aria-busy="true"
        >
          <span class="loading loading-spinner loading-md text-primary"></span>
        </div>
      </template>
    </ClientOnly>
  </section>
</template>

<script setup lang="ts">
import { useApi } from '~/composables/useApi'
import { useCartStore } from '~/stores/cart'
import type { PortalOrderPlacement, PortalPaymentMethodInput } from '~/types/domain'
import { isMembershipRequiredError } from '~/utils/portal-error'
import { buildOrderPayload } from '~/utils/portal-order'
import { unitLabelKey } from '~/utils/catalog'

defineOptions({ name: 'PortalCheckoutPage' })
definePageMeta({ layout: 'portal' })

const cart = useCartStore()
const api = useApi()
const toast = useToast()
const localePath = useLocalePath()
const { t } = useI18n()
const { formatCents } = useFormatters()

const paymentMethod = ref<PortalPaymentMethodInput>('upfront')
const submitting = ref(false)
const checkoutError = ref('')
const membershipBlocked = ref(false)

async function submitOrder() {
  if (cart.isEmpty || submitting.value) return

  submitting.value = true
  checkoutError.value = ''
  membershipBlocked.value = false

  try {
    const payload = buildOrderPayload(cart.lines, paymentMethod.value)
    const placement = await api.post<PortalOrderPlacement>('/portal/orders', {
      body: payload,
    })

    cart.clear()
    paymentMethod.value = 'upfront'
    toast.success(t('portal.cart.orderPlaced'))
    await navigateTo(
      `${localePath(`/portal/orders/${placement.order.id}`)}?placed=1`,
    )
  } catch (error) {
    if (isMembershipRequiredError(error)) {
      membershipBlocked.value = true
      return
    }
    const normalized = error as {
      data?: { error?: { message?: string } }
      message?: string
    }
    checkoutError.value =
      normalized.data?.error?.message
      || normalized.message
      || t('portal.cart.checkoutError')
    toast.error(checkoutError.value)
  } finally {
    submitting.value = false
  }
}
</script>
