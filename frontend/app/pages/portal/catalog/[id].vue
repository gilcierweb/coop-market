<template>
  <section class="space-y-6">
    <NuxtLink
      :to="localePath('/portal/catalog')"
      class="btn btn-ghost btn-sm -ml-2"
    >
      <span class="icon-[tabler--arrow-left] size-4"></span>
      {{ $t('portal.catalog.backToCatalog') }}
    </NuxtLink>

    <div
      v-if="pending"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center text-sm text-base-content/65"
      aria-busy="true"
    >
      {{ $t('portal.catalog.loading') }}
    </div>

    <div
      v-else-if="notFound"
      class="rounded-box border border-base-content/10 bg-base-100 p-10 text-center"
    >
      <h1 class="text-xl font-semibold">{{ $t('portal.catalog.notFoundTitle') }}</h1>
      <p class="mx-auto mt-2 max-w-md text-sm text-base-content/65">
        {{ $t('portal.catalog.notFoundDescription') }}
      </p>
      <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-primary btn-sm mt-5">
        {{ $t('portal.catalog.backToCatalog') }}
      </NuxtLink>
    </div>

    <div
      v-else-if="error || !product"
      class="rounded-box border border-error/30 bg-error/5 p-10 text-center"
    >
      <p class="text-sm text-error">{{ $t('portal.catalog.loadError') }}</p>
      <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-ghost btn-sm mt-4">
        {{ $t('portal.catalog.backToCatalog') }}
      </NuxtLink>
    </div>

    <article
      v-else
      class="grid gap-6 rounded-box border border-base-content/10 bg-base-100 p-6 shadow-md shadow-base-content/5 md:grid-cols-2"
    >
      <div class="flex min-h-64 items-center justify-center rounded-box bg-base-200">
        <span class="icon-[tabler--package] size-24 text-base-content/20"></span>
      </div>

      <div class="flex flex-col gap-4">
        <div>
          <p v-if="categoryName" class="text-xs font-medium uppercase tracking-wide text-primary">
            {{ categoryName }}
          </p>
          <h1 class="mt-1 text-2xl font-semibold text-base-content">{{ product.name }}</h1>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <span class="badge badge-ghost">
            {{ $t(unitLabelKey(product.unit_of_measure)) }}
          </span>
          <span
            class="badge"
            :class="product.available ? 'badge-success badge-soft' : 'badge-error badge-soft'"
          >
            {{ product.available ? $t('portal.catalog.inStock') : $t('portal.catalog.outOfStock') }}
          </span>
          <span class="badge badge-success">
            {{ $t('portal.catalog.discountBadge', { percent: product.discount_percent }) }}
          </span>
        </div>

        <div class="rounded-box bg-base-200/60 p-4">
          <p class="text-xs text-base-content/60">{{ $t('portal.catalog.memberPrice') }}</p>
          <p class="text-3xl font-bold text-primary">
            {{ formatCents(memberPrice, true) }}
          </p>
          <p class="mt-1 text-sm text-base-content/55">
            <span class="mr-2">{{ $t('portal.catalog.marketPrice') }}</span>
            <span class="line-through">{{ formatCents(product.market_price_cents, true) }}</span>
          </p>
        </div>

        <div class="mt-auto space-y-3">
          <div class="flex items-center gap-3">
            <div class="join">
              <button
                type="button"
                class="btn btn-sm join-item"
                :aria-label="$t('portal.cart.decreaseQuantity')"
                :disabled="quantity <= 1"
                @click="decreaseQuantity"
              >
                <span class="icon-[tabler--minus] size-4"></span>
              </button>
              <span class="btn btn-sm join-item pointer-events-none min-w-12" aria-live="polite">
                {{ quantity }}
              </span>
              <button
                type="button"
                class="btn btn-sm join-item"
                :aria-label="$t('portal.cart.increaseQuantity')"
                @click="increaseQuantity"
              >
                <span class="icon-[tabler--plus] size-4"></span>
              </button>
            </div>
            <span class="text-sm text-base-content/60">
              {{ $t('portal.catalog.quantityHint') }}
            </span>
          </div>

          <button
            type="button"
            class="btn btn-primary btn-wide"
            :disabled="!product.available"
            @click="addCurrentProduct"
          >
            <span class="icon-[tabler--cart-plus] size-5"></span>
            {{ $t('portal.cart.add') }}
          </button>
        </div>
      </div>
    </article>
  </section>
</template>

<script setup lang="ts">
import { useApiFetch } from '~/composables/useApi'
import type { CatalogProduct, Category } from '~/types/domain'
import { unitLabelKey } from '~/utils/catalog'

defineOptions({ name: 'PortalCatalogDetailPage' })
definePageMeta({ layout: 'portal' })

const route = useRoute()
const localePath = useLocalePath()
const { formatCents } = useFormatters()
const { t } = useI18n()
const cart = useCartStore()
const toast = useToast()

const quantity = ref(1)

function increaseQuantity() {
  quantity.value += 1
}

function decreaseQuantity() {
  if (quantity.value > 1) quantity.value -= 1
}

function addCurrentProduct() {
  if (!product.value || !product.value.available) return
  cart.addProduct(product.value, quantity.value)
  toast.success(t('portal.cart.addedToast', { name: product.value.name }))
}

const productId = computed(() => String(route.params.id ?? ''))

const { data: product, pending, error } = useApiFetch<CatalogProduct>(
  () => `/portal/catalog/products/${productId.value}`,
)
const { data: categories } = useApiFetch<Category[]>('/portal/catalog/categories')

const categoryName = computed(() =>
  categories.value?.find((category) => category.id === product.value?.category_id)?.name,
)

const memberPrice = computed(() => product.value?.member_price_cents ?? product.value?.market_price_cents ?? 0)

const notFound = computed(() => {
  const fetchError = error.value as { statusCode?: number; status?: number } | null
  return fetchError?.statusCode === 404 || fetchError?.status === 404
})
</script>
