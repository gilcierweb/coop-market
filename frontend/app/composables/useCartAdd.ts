import { useCartStore, type CartProductInput } from '~/stores/cart'

/**
 * Add-to-cart flow shared by the catalog pages. The store refuses products
 * from a different cooperative unit; this composable routes the refusal to
 * the unit conflict dialog mounted once in the portal layout, so pages only
 * call tryAdd and never own dialog state.
 */
export function useCartAdd() {
  const cart = useCartStore()
  const toast = useToast()
  const { t } = useI18n()

  const conflict = useState<CartProductInput | null>('portal-cart-conflict', () => null)
  const conflictQuantity = useState<number>('portal-cart-conflict-quantity', () => 1)

  function tryAdd(product: CartProductInput, quantity = 1) {
    if (cart.addProduct(product, quantity)) {
      toast.success(t('portal.cart.addedToast', { name: product.name }))
    } else {
      conflict.value = product
      conflictQuantity.value = quantity
    }
  }

  /** Keeps the cart as is and dismisses the conflict dialog. */
  function keepCart() {
    conflict.value = null
  }

  /** Empties the cart and adds the refused product from its own unit. */
  function replaceCartAndAdd() {
    const product = conflict.value
    const quantity = conflictQuantity.value
    conflict.value = null
    if (!product) return
    cart.clear()
    cart.addProduct(product, quantity)
    toast.success(t('portal.cart.addedToast', { name: product.name }))
  }

  return { conflict, tryAdd, keepCart, replaceCartAndAdd }
}
