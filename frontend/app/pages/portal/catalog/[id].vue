<template>
  <section class="space-y-5 sm:space-y-6">
    <NuxtLink
      :to="localePath('/portal/catalog')"
      class="btn btn-ghost btn-sm -ms-2"
    >
      <span class="icon-[tabler--arrow-left] size-4" aria-hidden="true"></span>
      {{ $t('portal.catalog.backToCatalog') }}
    </NuxtLink>

    <div
      v-if="pending"
      class="flex flex-col items-center justify-center gap-3 rounded-box border border-base-content/10 bg-base-100 p-16 text-center"
      aria-busy="true"
    >
      <span class="loading loading-spinner loading-lg text-primary" aria-hidden="true"></span>
      <p class="text-sm text-base-content/65">{{ $t('portal.catalog.loading') }}</p>
    </div>

    <div
      v-else-if="notFound"
      class="rounded-box border border-base-content/10 bg-base-100 px-6 py-16 text-center"
    >
      <span class="mx-auto flex size-16 items-center justify-center rounded-full bg-base-200 text-base-content/50">
        <span class="icon-[tabler--package-off] size-8" aria-hidden="true"></span>
      </span>
      <h1 class="mt-4 text-xl font-bold text-base-content">{{ $t('portal.catalog.notFoundTitle') }}</h1>
      <p class="mx-auto mt-2 max-w-md text-sm leading-relaxed text-base-content/70">
        {{ $t('portal.catalog.notFoundDescription') }}
      </p>
      <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-primary btn-sm mt-6">
        {{ $t('portal.catalog.backToCatalog') }}
      </NuxtLink>
    </div>

    <div
      v-else-if="error || !product"
      role="alert"
      class="rounded-box border border-error/30 bg-error/5 p-10 text-center"
    >
      <span class="icon-[tabler--alert-circle] mx-auto size-10 text-error" aria-hidden="true"></span>
      <p class="mt-3 text-sm font-medium text-error">{{ $t('portal.catalog.loadError') }}</p>
      <NuxtLink :to="localePath('/portal/catalog')" class="btn btn-ghost btn-sm mt-4">
        {{ $t('portal.catalog.backToCatalog') }}
      </NuxtLink>
    </div>

    <article
      v-else
      class="grid overflow-hidden rounded-box border border-base-content/10 bg-base-100 shadow-sm lg:grid-cols-2"
    >
      <div class="border-b border-base-content/10 bg-base-200/50 p-5 sm:p-8 lg:border-b-0 lg:border-e">
        <PortalProductVisual
          :name="product.name"
          :category-name="categoryName"
          variant="detail"
        />
      </div>

      <div class="flex flex-col gap-5 p-5 sm:p-8">
        <div class="space-y-2.5">
          <span
            v-if="categoryName"
            class="badge badge-primary badge-soft badge-sm gap-1 font-semibold"
          >
            <span class="icon-[tabler--tag] size-3.5" aria-hidden="true"></span>
            {{ categoryName }}
          </span>
          <h1 class="text-2xl font-extrabold tracking-tight text-base-content sm:text-3xl">
            {{ product.name }}
          </h1>
        </div>

        <div class="flex flex-wrap items-center gap-1.5">
          <span class="badge badge-ghost font-semibold">
            {{ $t(unitLabelKey(product.unit_of_measure)) }}
          </span>
          <span
            class="badge badge-soft gap-1 font-semibold"
            :class="product.available ? 'badge-success' : 'badge-error'"
          >
            <span class="size-1.5 rounded-full bg-current" aria-hidden="true"></span>
            {{ product.available ? $t('portal.catalog.inStock') : $t('portal.catalog.outOfStock') }}
          </span>
          <span
            v-if="product.discount_percent > 0"
            class="badge badge-success font-bold tabular-nums"
          >
            {{ $t('portal.catalog.discountBadge', { percent: product.discount_percent }) }}
          </span>
        </div>

        <div class="rounded-box border border-primary/15 bg-primary/5 p-5">
          <p class="text-xs font-bold uppercase tracking-wider text-primary">
            {{ $t('portal.catalog.memberPrice') }}
          </p>
          <p class="mt-1 text-4xl font-extrabold tracking-tight text-primary tabular-nums">
            {{ formatCents(memberPrice, true) }}
          </p>
          <p class="mt-2 flex flex-wrap items-center gap-x-2 text-sm text-base-content/65">
            <span>{{ $t('portal.catalog.marketPrice') }}</span>
            <span class="line-through tabular-nums">{{ formatCents(product.market_price_cents, true) }}</span>
          </p>
        </div>

        <div class="mt-auto space-y-4">
          <div class="flex flex-wrap items-center gap-3">
            <PortalQuantityStepper
              :quantity="quantity"
              :decrease-label="$t('portal.cart.decreaseQuantity')"
              :increase-label="$t('portal.cart.increaseQuantity')"
              :group-label="$t('portal.catalog.quantityHint')"
              :decrease-disabled="quantity <= 1"
              size="md"
              @decrease="decreaseQuantity"
              @increase="increaseQuantity"
            />
            <span class="text-sm font-medium text-base-content/70">
              {{ $t('portal.catalog.quantityHint') }}
            </span>
          </div>

          <button
            type="button"
            class="btn btn-primary btn-block min-h-12 text-base"
            :disabled="!product.available"
            @click="addCurrentProduct"
          >
            <span class="icon-[tabler--cart-plus] size-5" aria-hidden="true"></span>
            {{ $t('portal.cart.add') }}
          </button>

          <p class="flex items-start gap-2 text-xs leading-relaxed text-base-content/65">
            <span class="icon-[tabler--shield-check] mt-0.5 size-4 shrink-0 text-success" aria-hidden="true"></span>
            {{ $t('portal.cart.priceNote') }}
          </p>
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
  categories.value?.find((category) => category.id === product.value?.category_id)?.name ?? null,
)

const memberPrice = computed(() => product.value?.member_price_cents ?? product.value?.market_price_cents ?? 0)

const notFound = computed(() => {
  const fetchError = error.value as { statusCode?: number; status?: number } | null
  return fetchError?.statusCode === 404 || fetchError?.status === 404
})
</script>
