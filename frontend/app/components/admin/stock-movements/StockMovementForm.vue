<template>
  <form class="space-y-6" novalidate @submit.prevent="submit">
    <div class="grid gap-6 md:grid-cols-2">
      <div>
        <label class="label-text font-semibold" for="stockMovementProductId">
          {{ $t('admin.stockMovements.form.fields.productId.label') }}
          <span class="text-error">*</span>
        </label>
        <select
          id="stockMovementProductId"
          v-model="productId"
          class="select w-full"
          :class="{ 'is-invalid': errors.product_id }"
          :disabled="lookup.isLoading('products')"
        >
          <option value="">{{ $t('admin.stockMovements.form.placeholder') }}</option>
          <option v-for="product in products" :key="product.id" :value="product.id">
            {{ product.name || product.id }}
          </option>
        </select>
        <span v-if="errors.product_id" class="text-error text-xs mt-1 block">{{ errors.product_id }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="stockMovementType">
          {{ $t('admin.stockMovements.form.fields.movementType.label') }}
          <span class="text-error">*</span>
        </label>
        <select
          id="stockMovementType"
          v-model="movementType"
          class="select w-full"
          :class="{ 'is-invalid': errors.movement_type }"
        >
          <option value="">{{ $t('admin.stockMovements.form.placeholder') }}</option>
          <option v-for="movementTypeOption in MANUAL_MOVEMENT_TYPES" :key="movementTypeOption" :value="movementTypeOption">
            {{ $t(`admin.stockMovements.form.fields.movementType.options.${movementTypeOption}`) }}
          </option>
        </select>
        <span v-if="errors.movement_type" class="text-error text-xs mt-1 block">{{ errors.movement_type }}</span>
      </div>

      <div>
        <label class="label-text font-semibold" for="stockMovementQuantity">
          {{ $t('admin.stockMovements.form.fields.quantity.label') }}
          <span class="text-error">*</span>
        </label>
        <input
          id="stockMovementQuantity"
          v-model="quantity"
          type="number"
          min="1"
          step="1"
          class="input w-full"
          :class="{ 'is-invalid': errors.quantity }"
        />
        <span v-if="errors.quantity" class="text-error text-xs mt-1 block">{{ errors.quantity }}</span>
      </div>

      <div class="md:col-span-2">
        <label class="label-text font-semibold" for="stockMovementReferenceNote">
          {{ $t('admin.stockMovements.form.fields.referenceNote.label') }}
        </label>
        <textarea
          id="stockMovementReferenceNote"
          v-model="referenceNote"
          class="textarea w-full"
          rows="3"
          :maxlength="REFERENCE_NOTE_MAX_CHARS"
          :class="{ 'is-invalid': errors.reference_note }"
        ></textarea>
        <span v-if="errors.reference_note" class="text-error text-xs mt-1 block">{{ errors.reference_note }}</span>
      </div>
    </div>

    <div class="flex items-center justify-end gap-3 pt-4 border-t border-base-content/10">
      <NuxtLink :to="localePath('/admin/stock-movements')" class="btn btn-ghost">
        {{ $t('common.actions.cancel') }}
      </NuxtLink>
      <button type="submit" class="btn btn-primary" :disabled="saving">
        <span v-if="saving" class="icon-[tabler--loader-2] size-5 animate-spin"></span>
        <span v-else class="icon-[tabler--check] size-5"></span>
        {{
          saving
            ? $t('admin.stockMovements.form.actions.saving')
            : $t('admin.stockMovements.form.actions.submit')
        }}
      </button>
    </div>
  </form>
</template>

<script setup lang="ts">
import { toTypedSchema } from '@vee-validate/valibot'
import {
  MANUAL_MOVEMENT_TYPES,
  REFERENCE_NOTE_MAX_CHARS,
  buildStockMovementFormSchema,
  buildStockMovementPayload,
  stockMovementFormInitialValues,
} from '~/utils/stock-movement-form'
import type { StockMovementFormValues } from '~/utils/stock-movement-form'

const props = defineProps<{
  saving?: boolean
}>()

const emit = defineEmits<{
  submit: [values: Record<string, unknown>]
}>()

const { t } = useI18n()
const localePath = useLocalePath()
const lookup = useAdminLookup()

onMounted(() => {
  lookup.load('products')
})

const products = computed(() => lookup.getItems('products'))

// A computed schema so validation messages follow the active locale.
const schema = computed(() => toTypedSchema(buildStockMovementFormSchema(t)))

const { handleSubmit, errors, defineField } = useForm({
  validationSchema: schema,
  initialValues: stockMovementFormInitialValues(),
})

const [productId] = defineField('product_id')
const [movementType] = defineField('movement_type')
const [quantity] = defineField('quantity')
const [referenceNote] = defineField('reference_note')

const submit = handleSubmit((values) => {
  // Numeric inputs may hold number values after Vue's cast; the payload
  // builder coerces them with Number, so the form-value type is a boundary
  // annotation rather than a runtime guarantee.
  emit('submit', buildStockMovementPayload(values as StockMovementFormValues))
})
</script>
