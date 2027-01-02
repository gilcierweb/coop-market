<template>
  <form class="space-y-6" novalidate @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="productUnitId">
          {{ $t('admin.products.form.fields.unitId.label') }}
          <span class="text-error">*</span>
        </label>
        <select
          id="productUnitId"
          v-model="unitId"
          class="select w-full"
          :class="{ 'is-invalid': errors.unit_id }"
          :disabled="lookup.isLoading('units')"
        >
          <option value="">{{ $t('admin.products.form.placeholder') }}</option>
          <option v-for="unit in units" :key="unit.id" :value="unit.id">
            {{ unit.name || unit.id }}
          </option>
        </select>
        <span v-if="errors.unit_id" class="text-error text-xs mt-1 block">{{ errors.unit_id }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productCategoryId">
          {{ $t('admin.products.form.fields.categoryId.label') }}
          <span class="text-error">*</span>
        </label>
        <select
          id="productCategoryId"
          v-model="categoryId"
          class="select w-full"
          :class="{ 'is-invalid': errors.category_id }"
          :disabled="lookup.isLoading('categories')"
        >
          <option value="">{{ $t('admin.products.form.placeholder') }}</option>
          <option v-for="category in categories" :key="category.id" :value="category.id">
            {{ category.name || category.id }}
          </option>
        </select>
        <span v-if="errors.category_id" class="text-error text-xs mt-1 block">{{ errors.category_id }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productSupplierId">
          {{ $t('admin.products.form.fields.supplierId.label') }}
        </label>
        <select
          id="productSupplierId"
          v-model="supplierId"
          class="select w-full"
          :class="{ 'is-invalid': errors.supplier_id }"
          :disabled="lookup.isLoading('suppliers')"
        >
          <option value="">{{ $t('admin.products.form.placeholder') }}</option>
          <option v-for="supplier in suppliers" :key="supplier.id" :value="supplier.id">
            {{ supplier.name || supplier.legal_name || supplier.id }}
          </option>
        </select>
        <span v-if="errors.supplier_id" class="text-error text-xs mt-1 block">{{ errors.supplier_id }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productName">
          {{ $t('admin.products.form.fields.name.label') }}
          <span class="text-error">*</span>
        </label>
        <input
          id="productName"
          v-model="name"
          type="text"
          class="input w-full"
          :class="{ 'is-invalid': errors.name }"
        />
        <span v-if="errors.name" class="text-error text-xs mt-1 block">{{ errors.name }}</span>
      </div>

      <div class="md:col-span-2">
        <label class="label-text font-semibold" for="productDescription">
          {{ $t('admin.products.form.fields.description.label') }}
        </label>
        <textarea
          id="productDescription"
          v-model="description"
          class="textarea w-full"
          rows="3"
          :class="{ 'is-invalid': errors.description }"
        ></textarea>
        <span v-if="errors.description" class="text-error text-xs mt-1 block">{{ errors.description }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productBrand">
          {{ $t('admin.products.form.fields.brand.label') }}
        </label>
        <input
          id="productBrand"
          v-model="brand"
          type="text"
          class="input w-full"
          :class="{ 'is-invalid': errors.brand }"
        />
        <span v-if="errors.brand" class="text-error text-xs mt-1 block">{{ errors.brand }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productBarcode">
          {{ $t('admin.products.form.fields.barcode.label') }}
        </label>
        <input
          id="productBarcode"
          v-model="barcode"
          type="text"
          inputmode="numeric"
          class="input w-full"
          :class="{ 'is-invalid': errors.barcode }"
        />
        <span v-if="errors.barcode" class="text-error text-xs mt-1 block">{{ errors.barcode }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productUnitOfMeasure">
          {{ $t('admin.products.form.fields.unitOfMeasure.label') }}
          <span class="text-error">*</span>
        </label>
        <select
          id="productUnitOfMeasure"
          v-model="unitOfMeasure"
          class="select w-full"
          :class="{ 'is-invalid': errors.unit_of_measure }"
        >
          <option value="">{{ $t('admin.products.form.placeholder') }}</option>
          <option v-for="unit in UNIT_OF_MEASURE_VALUES" :key="unit" :value="unit">
            {{ $t(`admin.products.form.fields.unitOfMeasure.options.${unit}`) }}
          </option>
        </select>
        <span v-if="errors.unit_of_measure" class="text-error text-xs mt-1 block">{{ errors.unit_of_measure }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productStatus">
          {{ $t('admin.products.form.fields.status.label') }}
          <span class="text-error">*</span>
        </label>
        <select
          id="productStatus"
          v-model="status"
          class="select w-full"
          :class="{ 'is-invalid': errors.status }"
        >
          <option v-for="option in PRODUCT_STATUS_VALUES" :key="option" :value="option">
            {{ $t(`admin.products.form.fields.status.options.${option}`) }}
          </option>
        </select>
        <span v-if="errors.status" class="text-error text-xs mt-1 block">{{ errors.status }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productMarketPriceCents">
          {{ $t('admin.products.form.fields.marketPriceCents.label') }}
          <span class="text-error">*</span>
        </label>
        <input
          id="productMarketPriceCents"
          v-model="marketPriceCents"
          type="number"
          min="1"
          step="1"
          class="input w-full"
          :class="{ 'is-invalid': errors.market_price_cents }"
        />
        <span v-if="errors.market_price_cents" class="text-error text-xs mt-1 block">{{ errors.market_price_cents }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productDiscountPercent">
          {{ $t('admin.products.form.fields.discountPercent.label') }}
          <span class="text-error">*</span>
        </label>
        <input
          id="productDiscountPercent"
          v-model="discountPercent"
          type="number"
          :min="DISCOUNT_MIN_PERCENT"
          :max="DISCOUNT_MAX_PERCENT"
          step="1"
          class="input w-full"
          :class="{ 'is-invalid': errors.discount_percent }"
        />
        <span v-if="errors.discount_percent" class="text-error text-xs mt-1 block">{{ errors.discount_percent }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productCostPriceCents">
          {{ $t('admin.products.form.fields.costPriceCents.label') }}
        </label>
        <input
          id="productCostPriceCents"
          v-model="costPriceCents"
          type="number"
          min="1"
          step="1"
          class="input w-full"
          :class="{ 'is-invalid': errors.cost_price_cents }"
        />
        <span v-if="errors.cost_price_cents" class="text-error text-xs mt-1 block">{{ errors.cost_price_cents }}</span>
      </div>

      <div class="md:col-span-2">
        <p
          v-if="memberPriceCents !== null"
          class="rounded-field bg-primary/10 px-4 py-3 text-sm font-semibold text-primary"
        >
          {{ $t('admin.products.form.memberPrice', { price: formatCentsBRL(memberPriceCents) }) }}
        </p>
      </div>

      <!-- Initial balance only exists at creation; afterwards stock moves
           through stock movements, so the edit form never rewrites it. -->
      <div v-if="mode === 'create'">
        <label class="label-text font-semibold" for="productStockQuantity">
          {{ $t('admin.products.form.fields.stockQuantity.label') }}
        </label>
        <input
          id="productStockQuantity"
          v-model="stockQuantity"
          type="number"
          min="0"
          step="1"
          class="input w-full"
          :class="{ 'is-invalid': errors.stock_quantity }"
        />
        <span v-if="errors.stock_quantity" class="text-error text-xs mt-1 block">{{ errors.stock_quantity }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productMinStockQuantity">
          {{ $t('admin.products.form.fields.minStockQuantity.label') }}
        </label>
        <input
          id="productMinStockQuantity"
          v-model="minStockQuantity"
          type="number"
          min="0"
          step="1"
          class="input w-full"
          :class="{ 'is-invalid': errors.min_stock_quantity }"
        />
        <span v-if="errors.min_stock_quantity" class="text-error text-xs mt-1 block">{{ errors.min_stock_quantity }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="productExpiresOn">
          {{ $t('admin.products.form.fields.expiresOn.label') }}
        </label>
        <input
          id="productExpiresOn"
          v-model="expiresOn"
          type="date"
          class="input w-full"
          :class="{ 'is-invalid': errors.expires_on }"
        />
        <span v-if="errors.expires_on" class="text-error text-xs mt-1 block">{{ errors.expires_on }}</span>
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/products')" class="btn btn-ghost">
        {{ $t('common.actions.cancel') }}
      </NuxtLink>
      <button type="submit" class="btn btn-primary" :disabled="saving">
        <span v-if="saving" class="icon-[tabler--loader-2] size-5 animate-spin"></span>
        <span v-else class="icon-[tabler--check] size-5"></span>
        {{
          saving
            ? $t('admin.products.form.actions.saving')
            : mode === 'edit'
              ? $t('admin.products.form.actions.submitEdit')
              : $t('admin.products.form.actions.submit')
        }}
      </button>
    </div>
  </form>
</template>

<script setup lang="ts">
import { toTypedSchema } from '@vee-validate/valibot'
import { formatCentsBRL } from '~/utils/format-money'
import {
  DISCOUNT_MAX_PERCENT,
  DISCOUNT_MIN_PERCENT,
  PRODUCT_STATUS_VALUES,
  UNIT_OF_MEASURE_VALUES,
  buildProductFormSchema,
  buildProductPayload,
  buildProductUpdatePayload,
  computeMemberPriceCents,
  productFormInitialValues,
} from '~/utils/product-form'
import type { ProductFormValues } from '~/utils/product-form'

const props = withDefaults(
  defineProps<{
    saving?: boolean
    mode?: 'create' | 'edit'
    initialValues?: ProductFormValues
  }>(),
  {
    saving: false,
    mode: 'create',
    initialValues: undefined,
  },
)

const emit = defineEmits<{
  submit: [values: Record<string, unknown>]
}>()

const { t } = useI18n()
const localePath = useLocalePath()
const lookup = useAdminLookup()

onMounted(() => {
  lookup.load('units')
  lookup.load('categories')
  lookup.load('suppliers')
})

const units = computed(() => lookup.getItems('units'))
const categories = computed(() => lookup.getItems('categories'))
const suppliers = computed(() => lookup.getItems('suppliers'))

// A computed schema so validation messages follow the active locale.
const schema = computed(() => toTypedSchema(buildProductFormSchema(t)))

const { handleSubmit, errors, defineField } = useForm({
  validationSchema: schema,
  initialValues: props.initialValues ?? productFormInitialValues(),
})

const [unitId] = defineField('unit_id')
const [categoryId] = defineField('category_id')
const [supplierId] = defineField('supplier_id')
const [name] = defineField('name')
const [description] = defineField('description')
const [unitOfMeasure] = defineField('unit_of_measure')
const [marketPriceCents] = defineField('market_price_cents')
const [costPriceCents] = defineField('cost_price_cents')
const [discountPercent] = defineField('discount_percent')
const [barcode] = defineField('barcode')
const [brand] = defineField('brand')
const [expiresOn] = defineField('expires_on')
const [stockQuantity] = defineField('stock_quantity')
const [minStockQuantity] = defineField('min_stock_quantity')
const [status] = defineField('status')

// The database generates the member price; showing it while the admin types
// turns an invisible formula into feedback on the only number that matters.
const memberPriceCents = computed(() =>
  computeMemberPriceCents(marketPriceCents.value, discountPercent.value),
)

const submit = handleSubmit((values) => {
  // Numeric inputs may hold number values after Vue's cast; payload builders
  // coerce with Number, so cast through the declared form-value shape.
  const formValues = values as ProductFormValues
  emit(
    'submit',
    props.mode === 'edit'
      ? buildProductUpdatePayload(formValues)
      : buildProductPayload(formValues),
  )
})
</script>
