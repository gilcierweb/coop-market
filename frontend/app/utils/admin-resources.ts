import type { LookupEntity } from '~/composables/useAdminLookup'

export type AdminFieldOption = {
  label: string
  value: string | number
}

export type AdminFieldType =
  | 'text'
  | 'number'
  | 'textarea'
  | 'select'
  | 'email'
  | 'date'
  | 'datetime-local'
  | 'json'
  | 'checkbox'
  | 'time'
  | 'decimal'

export type AdminFieldFormat =
  | 'text'
  | 'datetime'
  | 'date'
  | 'boolean'
  | 'json'
  | 'numeric'
  | 'currency'

export type AdminFormField = {
  key: string
  label: string
  type?: AdminFieldType
  placeholder?: string
  required?: boolean
  options?: AdminFieldOption[]
  defaultValue?: any
  help?: string
  lookupEntity?: LookupEntity
  rows?: number
  step?: string
}

export type AdminTableColumn = {
  key: string
  label: string
  format?: AdminFieldFormat
  lookupEntity?: LookupEntity
}

export type AdminResourceGroup = 'core' | 'management'

export type AdminResourceConfig = {
  slug: string
  label: string
  singularLabel: string
  description: string
  group: AdminResourceGroup
  icon: string
  endpoint: string
  fields: AdminFormField[]
  columns: AdminTableColumn[]
  titleKey?: string
  canCreate?: boolean
  canEdit?: boolean
  canDelete?: boolean
  canShow?: boolean
}

function idField(
  key: string,
  label: string,
  options: Partial<AdminFormField> = {},
): AdminFormField {
  return {
    key,
    label,
    type: 'text',
    placeholder: 'UUID',
    ...options,
  }
}

function lookupField(
  key: string,
  label: string,
  lookupEntity: LookupEntity,
  options: Partial<AdminFormField> = {},
): AdminFormField {
  return {
    key,
    label,
    type: 'select',
    lookupEntity,
    ...options,
  }
}

function jsonField(
  key: string,
  label: string,
  options: Partial<AdminFormField> = {},
): AdminFormField {
  return {
    key,
    label,
    type: 'json',
    defaultValue: '{}',
    placeholder: '{\n  "key": "value"\n}',
    ...options,
  }
}

export const ADMIN_RESOURCES: AdminResourceConfig[] = [
  {
    slug: 'users',
    label: 'Usuários',
    singularLabel: 'Usuário',
    description: 'Consulta operacional dos usuários e seus dados públicos de cadastro.',
    group: 'management',
    icon: 'user',
    endpoint: '/admin/users',
    titleKey: 'email',
    canCreate: false,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [],
    columns: [
      { key: 'display_name', label: 'Nome de exibição' },
      { key: 'email', label: 'Email' },
      { key: 'roles', label: 'Cargos' },
      { key: 'first_name', label: 'Nome' },
      { key: 'last_name', label: 'Sobrenome' },
    ],
  },
  {
    slug: 'permissions',
    label: 'Permissões',
    singularLabel: 'Permissão',
    description:
      'Catálogo de permissões do sistema: o código resource:action, os cargos que a carregam e o efeito de cada vínculo.',
    group: 'management',
    icon: 'key',
    endpoint: '/admin/permissions',
    titleKey: 'code',
    canCreate: true,
    canEdit: true,
    canDelete: true,
    canShow: false,
    fields: [],
    columns: [
      { key: 'name', label: 'admin.permissions.table.name' },
      { key: 'code', label: 'admin.permissions.table.code' },
      { key: 'description', label: 'admin.permissions.table.description' },
      { key: 'roles', label: 'admin.permissions.table.roles' },
      { key: 'updated_at', label: 'admin.permissions.table.updated', format: 'datetime' },
    ],
  },
  {
    slug: 'roles',
    label: 'Cargos',
    singularLabel: 'Cargo',
    description: 'Papéis de acesso associados a usuários e escopos específicos.',
    group: 'management',
    icon: 'shield',
    endpoint: '/admin/roles',
    titleKey: 'name',
    canCreate: true,
    canEdit: true,
    canDelete: true,
    canShow: true,
    fields: [
      { key: 'name', label: 'Nome', required: true, placeholder: 'admin' },
      { key: 'resource_type', label: 'Tipo de recurso', placeholder: 'company' },
      idField('resource_id', 'ID do recurso'),
    ],
    columns: [
      { key: 'name', label: 'Nome' },
      { key: 'resource_type', label: 'Tipo de recurso' },
      { key: 'resource_id', label: 'ID do recurso' },
      { key: 'updated_at', label: 'Atualizado em', format: 'datetime' },
    ],
  },
  {
    slug: 'audit-logs',
    label: 'Auditoria',
    singularLabel: 'Log',
    description: 'Trilha de auditoria para ações críticas e eventos relevantes.',
    group: 'management',
    icon: 'history',
    endpoint: '/admin/audit-logs',
    titleKey: 'action',
    canCreate: true,
    canEdit: true,
    canDelete: true,
    canShow: true,
    fields: [
      lookupField('actor_user_id', 'Usuário executor', 'users'),
      { key: 'actor_role_snapshot', label: 'Perfil capturado' },
      { key: 'action', label: 'Ação', required: true, placeholder: 'user.created' },
      { key: 'resource_type', label: 'Tipo de recurso', required: true, placeholder: 'user' },
      idField('resource_id', 'ID do recurso'),
      { key: 'ip_address', label: 'IP' },
      { key: 'user_agent', label: 'User agent', type: 'textarea' },
      idField('request_id', 'Request ID'),
      jsonField('changes', 'Changes'),
      jsonField('metadata', 'Metadata'),
    ],
    columns: [
      { key: 'action', label: 'Ação' },
      { key: 'resource_type', label: 'Recurso' },
      { key: 'actor_user_id', label: 'Executor', lookupEntity: 'users' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'units',
    label: 'Unidades',
    singularLabel: 'Unidade',
    description: 'Unidades operacionais da cooperativa.',
    group: 'core',
    icon: 'building',
    endpoint: '/admin/units',
    titleKey: 'name',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      { key: 'name', label: 'Nome', required: true, type: 'text' },
      { key: 'city', label: 'Cidade', required: true, type: 'text' },
      { key: 'state', label: 'UF', required: true, type: 'text' },
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Active' },
    ],
    columns: [
      { key: 'name', label: 'Nome' },
      { key: 'city', label: 'Cidade' },
      { key: 'state', label: 'UF' },
      { key: 'status', label: 'Status' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'categories',
    label: 'Categorias',
    singularLabel: 'Categoria',
    description: 'Categorias de produtos.',
    group: 'core',
    icon: 'category',
    endpoint: '/admin/categories',
    titleKey: 'name',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      { key: 'name', label: 'Nome', required: true, type: 'text' },
      { key: 'slug', label: 'Slug', required: true, type: 'text' },
    ],
    columns: [
      { key: 'name', label: 'Nome' },
      { key: 'slug', label: 'Slug' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'suppliers',
    label: 'Fornecedores',
    singularLabel: 'Fornecedor',
    description: 'Fornecedores cadastrados.',
    group: 'core',
    icon: 'truck',
    endpoint: '/admin/suppliers',
    titleKey: 'legal_name',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      { key: 'legal_name', label: 'Razão social', required: true, type: 'text' },
      { key: 'trade_name', label: 'Nome fantasia', type: 'text' },
      { key: 'tax_id', label: 'Documento', required: true, type: 'text' },
      { key: 'email', label: 'Email', type: 'email' },
      { key: 'phone', label: 'Telefone', type: 'text' },
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Active' },
    ],
    columns: [
      { key: 'legal_name', label: 'Razão social' },
      { key: 'tax_id', label: 'Documento' },
      { key: 'status', label: 'Status' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'products',
    label: 'Produtos',
    singularLabel: 'Produto',
    description: 'Produtos disponíveis por unidade.',
    group: 'core',
    icon: 'package',
    endpoint: '/admin/products',
    titleKey: 'name',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('unit_id', 'Unidade', 'units', { required: true }),
      lookupField('category_id', 'Categoria', 'categories', { required: true }),
      lookupField('supplier_id', 'Fornecedor', 'suppliers'),
      { key: 'name', label: 'Nome', required: true, type: 'text' },
      { key: 'description', label: 'Descrição', type: 'textarea' },
      { key: 'brand', label: 'Marca', type: 'text' },
      { key: 'barcode', label: 'Código de barras', type: 'text' },
      { key: 'unit_of_measure', label: 'Unidade de medida', required: true, type: 'text', defaultValue: 'Unit' },
      { key: 'market_price_cents', label: 'Preço mercado (centavos)', required: true, type: 'number' },
      { key: 'cost_price_cents', label: 'Preço de custo (centavos)', type: 'number' },
      { key: 'discount_percent', label: 'Desconto (%)', required: true, type: 'number' },
      { key: 'stock_quantity', label: 'Estoque', type: 'number', defaultValue: 0 },
      { key: 'min_stock_quantity', label: 'Estoque mínimo', type: 'number', defaultValue: 0 },
      { key: 'expires_on', label: 'Validade', type: 'date' },
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Active' },
    ],
    columns: [
      { key: 'name', label: 'Nome' },
      { key: 'unit_id', label: 'Unidade', lookupEntity: 'units' },
      { key: 'category_id', label: 'Categoria', lookupEntity: 'categories' },
      { key: 'market_price_cents', label: 'Preço mercado', format: 'numeric' },
      { key: 'stock_quantity', label: 'Estoque', format: 'numeric' },
      { key: 'status', label: 'Status' },
    ],
  },
  {
    slug: 'membership-requests',
    label: 'Solicitações de associação',
    singularLabel: 'Solicitação de associação',
    description: 'Solicitações de associação enviadas por candidatos.',
    group: 'core',
    icon: 'user-plus',
    endpoint: '/admin/membership-requests',
    titleKey: 'full_name',
    canCreate: false,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [],
    columns: [],
  },
  {
    slug: 'members',
    label: 'Membros',
    singularLabel: 'Membro',
    description: 'Membros cooperados.',
    group: 'core',
    icon: 'users',
    endpoint: '/admin/members',
    titleKey: 'membership_number',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('user_id', 'Usuário', 'users', { required: true }),
      lookupField('unit_id', 'Unidade', 'units', { required: true }),
      { key: 'membership_number', label: 'Matrícula', required: true, type: 'text' },
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Pending' },
      { key: 'joined_at', label: 'Data de adesão', type: 'date' },
    ],
    columns: [
      { key: 'membership_number', label: 'Matrícula' },
      { key: 'user_id', label: 'Usuário', lookupEntity: 'users' },
      { key: 'unit_id', label: 'Unidade', lookupEntity: 'units' },
      { key: 'status', label: 'Status' },
      { key: 'joined_at', label: 'Adesão', format: 'date' },
    ],
  },
  {
    slug: 'orders',
    label: 'Pedidos',
    singularLabel: 'Pedido',
    description: 'Pedidos dos membros.',
    group: 'management',
    icon: 'shopping-cart',
    endpoint: '/admin/orders',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('member_id', 'Membro', 'members', { required: true }),
      lookupField('unit_id', 'Unidade', 'units', { required: true }),
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Open' },
      { key: 'payment_method', label: 'Forma de pagamento', required: true, type: 'text', defaultValue: 'Upfront' },
    ],
    columns: [
      { key: 'id', label: 'ID' },
      { key: 'member_id', label: 'Membro', lookupEntity: 'members' },
      { key: 'status', label: 'Status' },
      { key: 'payment_method', label: 'Pagamento' },
      { key: 'total_amount_cents', label: 'Total (centavos)', format: 'numeric' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'payments',
    label: 'Pagamentos',
    singularLabel: 'Pagamento',
    description: 'Pagamentos registrados.',
    group: 'management',
    icon: 'credit-card',
    endpoint: '/admin/payments',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('member_id', 'Membro', 'members', { required: true }),
      { key: 'purpose', label: 'Finalidade', required: true, type: 'text', defaultValue: 'Order' },
      lookupField('order_id', 'Pedido', 'orders'),
      idField('capital_share_id', 'Cota capital'),
      { key: 'amount_cents', label: 'Valor (centavos)', required: true, type: 'number' },
      { key: 'method', label: 'Método', required: true, type: 'text', defaultValue: 'Pix' },
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Pending' },
      { key: 'gateway_reference', label: 'Referência gateway', type: 'text' },
      { key: 'paid_at', label: 'Pago em', type: 'datetime-local' },
    ],
    columns: [
      { key: 'member_id', label: 'Membro', lookupEntity: 'members' },
      { key: 'purpose', label: 'Finalidade' },
      { key: 'amount_cents', label: 'Valor', format: 'numeric' },
      { key: 'method', label: 'Método' },
      { key: 'status', label: 'Status' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'purchase-requests',
    label: 'Requisições de compra',
    singularLabel: 'Requisição de compra',
    description: 'Requisições de compra para fornecedores.',
    group: 'management',
    icon: 'file-text',
    endpoint: '/admin/purchase-requests',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('created_by', 'Criado por', 'users', { required: true }),
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Draft' },
    ],
    columns: [
      { key: 'id', label: 'ID' },
      { key: 'created_by', label: 'Criado por', lookupEntity: 'users' },
      { key: 'status', label: 'Status' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'capital-shares',
    label: 'Cotas de capital',
    singularLabel: 'Cota de capital',
    description: 'Cotas de capital integralizado pelos membros.',
    group: 'management',
    icon: 'coin',
    endpoint: '/admin/capital-shares',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('member_id', 'Membro', 'members', { required: true }),
      { key: 'amount_cents', label: 'Valor (centavos)', required: true, type: 'number' },
      { key: 'payment_status', label: 'Status do pagamento', required: true, type: 'text', defaultValue: 'Pending' },
      { key: 'paid_at', label: 'Pago em', type: 'datetime-local' },
    ],
    columns: [
      { key: 'member_id', label: 'Membro', lookupEntity: 'members' },
      { key: 'amount_cents', label: 'Valor (centavos)', format: 'numeric' },
      { key: 'payment_status', label: 'Status' },
      { key: 'paid_at', label: 'Pago em', format: 'datetime' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'credit-ledgers',
    label: 'Contas de crédito',
    singularLabel: 'Conta de crédito',
    description: 'Limite e saldo de crédito dos membros.',
    group: 'management',
    icon: 'wallet',
    endpoint: '/admin/credit-ledgers',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('member_id', 'Membro', 'members', { required: true }),
      { key: 'credit_limit_cents', label: 'Limite (centavos)', required: true, type: 'number' },
      { key: 'balance_cents', label: 'Saldo (centavos)', required: true, type: 'number', defaultValue: 0 },
    ],
    columns: [
      { key: 'member_id', label: 'Membro', lookupEntity: 'members' },
      { key: 'credit_limit_cents', label: 'Limite', format: 'numeric' },
      { key: 'balance_cents', label: 'Saldo', format: 'numeric' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'financial-entries',
    label: 'Lançamentos financeiros',
    singularLabel: 'Lançamento financeiro',
    description: 'Lançamentos financeiros do cooperado.',
    group: 'management',
    icon: 'receipt',
    endpoint: '/admin/financial-entries',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('member_id', 'Membro', 'members', { required: true }),
      lookupField('order_id', 'Pedido', 'orders'),
      idField('payment_id', 'Pagamento'),
      idField('surplus_id', 'Sobra'),
      idField('reverses_entry_id', 'Estorno de lançamento'),
      { key: 'entry_type', label: 'Tipo', required: true, type: 'text', defaultValue: 'Contribution' },
      { key: 'amount_cents', label: 'Valor (centavos)', required: true, type: 'number' },
      { key: 'reference_note', label: 'Observação', type: 'textarea' },
      lookupField('created_by', 'Criado por', 'users', { required: true }),
    ],
    columns: [
      { key: 'member_id', label: 'Membro', lookupEntity: 'members' },
      { key: 'entry_type', label: 'Tipo' },
      { key: 'amount_cents', label: 'Valor', format: 'numeric' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'supplier-users',
    label: 'Usuários de fornecedor',
    singularLabel: 'Usuário de fornecedor',
    description: 'Vínculo entre usuários e fornecedores.',
    group: 'core',
    icon: 'user',
    endpoint: '/admin/supplier-users',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('supplier_id', 'Fornecedor', 'suppliers', { required: true }),
      lookupField('user_id', 'Usuário', 'users', { required: true }),
    ],
    columns: [
      { key: 'supplier_id', label: 'Fornecedor', lookupEntity: 'suppliers' },
      { key: 'user_id', label: 'Usuário', lookupEntity: 'users' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'kyc-verifications',
    label: 'Verificações KYC',
    singularLabel: 'Verificação KYC',
    description: 'Verificações de identidade dos membros.',
    group: 'management',
    icon: 'shield-check',
    endpoint: '/admin/kyc-verifications',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('member_id', 'Membro', 'members', { required: true }),
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Pending' },
      lookupField('reviewed_by', 'Revisado por', 'users'),
      { key: 'reviewed_at', label: 'Revisado em', type: 'datetime-local' },
      { key: 'rejection_reason', label: 'Motivo da rejeição', type: 'textarea' },
    ],
    columns: [
      { key: 'member_id', label: 'Membro', lookupEntity: 'members' },
      { key: 'status', label: 'Status' },
      { key: 'reviewed_at', label: 'Revisado em', format: 'datetime' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'kyc-documents',
    label: 'Documentos KYC',
    singularLabel: 'Documento KYC',
    description: 'Documentos enviados para verificação KYC.',
    group: 'management',
    icon: 'file',
    endpoint: '/admin/kyc-documents',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      idField('verification_id', 'Verificação KYC', { required: true }),
      { key: 'document_type', label: 'Tipo de documento', required: true, type: 'text', defaultValue: 'IdFront' },
      { key: 'storage_key', label: 'Chave de armazenamento', required: true, type: 'text' },
    ],
    columns: [
      { key: 'verification_id', label: 'Verificação' },
      { key: 'document_type', label: 'Tipo' },
      { key: 'storage_key', label: 'Storage key' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'surpluses',
    label: 'Sobras',
    singularLabel: 'Sobra',
    description: 'Sobras apuradas por período e unidade.',
    group: 'management',
    icon: 'chart-bar',
    endpoint: '/admin/surpluses',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('unit_id', 'Unidade', 'units', { required: true }),
      { key: 'period_start', label: 'Início do período', required: true, type: 'date' },
      { key: 'period_end', label: 'Fim do período', required: true, type: 'date' },
      { key: 'total_amount_cents', label: 'Total (centavos)', required: true, type: 'number' },
      { key: 'distribution_criteria', label: 'Critério de distribuição', required: true, type: 'text', defaultValue: 'Purchases' },
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Calculated' },
      { key: 'assembly_minutes_reference', label: 'Referência da ata', type: 'text' },
      lookupField('approved_by', 'Aprovado por', 'users'),
      { key: 'approved_at', label: 'Aprovado em', type: 'datetime-local' },
    ],
    columns: [
      { key: 'unit_id', label: 'Unidade', lookupEntity: 'units' },
      { key: 'period_start', label: 'Início', format: 'date' },
      { key: 'period_end', label: 'Fim', format: 'date' },
      { key: 'total_amount_cents', label: 'Total', format: 'numeric' },
      { key: 'status', label: 'Status' },
    ],
  },
  {
    slug: 'surplus-distributions',
    label: 'Distribuições de sobras',
    singularLabel: 'Distribuição de sobra',
    description: 'Distribuição de sobras por membro.',
    group: 'management',
    icon: 'arrows-split',
    endpoint: '/admin/surplus-distributions',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: false,
    fields: [
      idField('surplus_id', 'Sobra', { required: true }),
      lookupField('member_id', 'Membro', 'members', { required: true }),
      { key: 'amount_cents', label: 'Valor (centavos)', required: true, type: 'number' },
      { key: 'paid_at', label: 'Pago em', type: 'datetime-local' },
    ],
    columns: [
      { key: 'surplus_id', label: 'Sobra' },
      { key: 'member_id', label: 'Membro', lookupEntity: 'members' },
      { key: 'amount_cents', label: 'Valor', format: 'numeric' },
      { key: 'paid_at', label: 'Pago em', format: 'datetime' },
    ],
  },
  {
    slug: 'stock-movements',
    label: 'Movimentações de estoque',
    singularLabel: 'Movimentação de estoque',
    description: 'Movimentações de estoque por produto.',
    group: 'management',
    icon: 'transfer',
    endpoint: '/admin/stock-movements',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: false,
    fields: [
      lookupField('product_id', 'Produto', 'products', { required: true }),
      { key: 'movement_type', label: 'Tipo', required: true, type: 'text', defaultValue: 'Entry' },
      { key: 'quantity', label: 'Quantidade', required: true, type: 'number' },
      lookupField('order_id', 'Pedido', 'orders'),
      lookupField('purchase_request_id', 'Requisição de compra', 'purchase_requests'),
      { key: 'reference_note', label: 'Observação', type: 'textarea' },
      lookupField('created_by', 'Criado por', 'users', { required: true }),
    ],
    columns: [
      { key: 'product_id', label: 'Produto', lookupEntity: 'products' },
      { key: 'movement_type', label: 'Tipo' },
      { key: 'quantity', label: 'Quantidade', format: 'numeric' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'notifications',
    label: 'Notificações',
    singularLabel: 'Notificação',
    description: 'Notificações enviadas aos usuários.',
    group: 'management',
    icon: 'bell',
    endpoint: '/admin/notifications',
    titleKey: 'title',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('user_id', 'Usuário', 'users', { required: true }),
      { key: 'channel', label: 'Canal', required: true, type: 'text', defaultValue: 'Email' },
      { key: 'kind', label: 'Tipo', required: true, type: 'text', defaultValue: 'OrderStatus' },
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Pending' },
      { key: 'title', label: 'Título', required: true, type: 'text' },
      { key: 'body', label: 'Conteúdo', required: true, type: 'textarea' },
      { key: 'sent_at', label: 'Enviado em', type: 'datetime-local' },
      { key: 'read_at', label: 'Lido em', type: 'datetime-local' },
    ],
    columns: [
      { key: 'user_id', label: 'Usuário', lookupEntity: 'users' },
      { key: 'channel', label: 'Canal' },
      { key: 'kind', label: 'Tipo' },
      { key: 'status', label: 'Status' },
      { key: 'title', label: 'Título' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'push-devices',
    label: 'Dispositivos push',
    singularLabel: 'Dispositivo push',
    description: 'Dispositivos registrados para push.',
    group: 'management',
    icon: 'device-mobile',
    endpoint: '/admin/push-devices',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('user_id', 'Usuário', 'users', { required: true }),
      { key: 'platform', label: 'Plataforma', required: true, type: 'text', defaultValue: 'Android' },
      { key: 'push_token', label: 'Token push', required: true, type: 'text' },
      { key: 'last_seen_at', label: 'Visto em', type: 'datetime-local' },
    ],
    columns: [
      { key: 'user_id', label: 'Usuário', lookupEntity: 'users' },
      { key: 'platform', label: 'Plataforma' },
      { key: 'last_seen_at', label: 'Visto em', format: 'datetime' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'oauth-identities',
    label: 'Identidades OAuth',
    singularLabel: 'Identidade OAuth',
    description: 'Identidades OAuth vinculadas aos usuários.',
    group: 'management',
    icon: 'key',
    endpoint: '/admin/oauth-identities',
    titleKey: 'provider_user_id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('user_id', 'Usuário', 'users', { required: true }),
      { key: 'provider', label: 'Provedor', required: true, type: 'text', defaultValue: 'Google' },
      { key: 'provider_user_id', label: 'ID no provedor', required: true, type: 'text' },
    ],
    columns: [
      { key: 'user_id', label: 'Usuário', lookupEntity: 'users' },
      { key: 'provider', label: 'Provedor' },
      { key: 'provider_user_id', label: 'ID no provedor' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'supplier-quotes',
    label: 'Cotações de fornecedor',
    singularLabel: 'Cotação de fornecedor',
    description: 'Cotações enviadas por fornecedores.',
    group: 'management',
    icon: 'file-dollar',
    endpoint: '/admin/supplier-quotes',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: true,
    fields: [
      lookupField('purchase_request_id', 'Requisição de compra', 'purchase_requests', { required: true }),
      lookupField('supplier_id', 'Fornecedor', 'suppliers', { required: true }),
      { key: 'status', label: 'Status', required: true, type: 'text', defaultValue: 'Submitted' },
      { key: 'valid_until', label: 'Válida até', type: 'date' },
    ],
    columns: [
      { key: 'purchase_request_id', label: 'Requisição', lookupEntity: 'purchase_requests' },
      { key: 'supplier_id', label: 'Fornecedor', lookupEntity: 'suppliers' },
      { key: 'status', label: 'Status' },
      { key: 'valid_until', label: 'Validade', format: 'date' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'supplier-quote-items',
    label: 'Itens da cotação',
    singularLabel: 'Item da cotação',
    description: 'Itens de cotação de fornecedor.',
    group: 'management',
    icon: 'list',
    endpoint: '/admin/supplier-quote-items',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: false,
    fields: [
      idField('quote_id', 'Cotação', { required: true }),
      idField('purchase_request_item_id', 'Item da requisição', { required: true }),
      { key: 'unit_price_cents', label: 'Preço unitário (centavos)', required: true, type: 'number' },
    ],
    columns: [
      { key: 'quote_id', label: 'Cotação' },
      { key: 'purchase_request_item_id', label: 'Item da requisição' },
      { key: 'unit_price_cents', label: 'Preço unitário', format: 'numeric' },
    ],
  },
  {
    slug: 'order-items',
    label: 'Itens do pedido',
    singularLabel: 'Item do pedido',
    description: 'Itens dos pedidos.',
    group: 'management',
    icon: 'list-details',
    endpoint: '/admin/order-items',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: false,
    fields: [
      lookupField('order_id', 'Pedido', 'orders', { required: true }),
      lookupField('product_id', 'Produto', 'products', { required: true }),
      { key: 'quantity', label: 'Quantidade', required: true, type: 'number' },
      { key: 'unit_price_cents', label: 'Preço unitário (centavos)', required: true, type: 'number' },
    ],
    columns: [
      { key: 'order_id', label: 'Pedido', lookupEntity: 'orders' },
      { key: 'product_id', label: 'Produto', lookupEntity: 'products' },
      { key: 'quantity', label: 'Qtd', format: 'numeric' },
      { key: 'unit_price_cents', label: 'Preço unitário', format: 'numeric' },
      { key: 'created_at', label: 'Criado em', format: 'datetime' },
    ],
  },
  {
    slug: 'purchase-request-items',
    label: 'Itens da requisição',
    singularLabel: 'Item da requisição',
    description: 'Itens das requisições de compra.',
    group: 'management',
    icon: 'list-check',
    endpoint: '/admin/purchase-request-items',
    titleKey: 'id',
    canCreate: true,
    canEdit: false,
    canDelete: false,
    canShow: false,
    fields: [
      lookupField('purchase_request_id', 'Requisição de compra', 'purchase_requests', { required: true }),
      lookupField('product_id', 'Produto', 'products', { required: true }),
      { key: 'quantity', label: 'Quantidade', required: true, type: 'number' },
    ],
    columns: [
      { key: 'purchase_request_id', label: 'Requisição', lookupEntity: 'purchase_requests' },
      { key: 'product_id', label: 'Produto', lookupEntity: 'products' },
      { key: 'quantity', label: 'Qtd', format: 'numeric' },
    ],
  },
]

export const ADMIN_RESOURCE_GROUP_LABELS: Record<AdminResourceGroup, string> = {
  core: 'Estrutura Organizacional',
  management: 'Gestão',
}

export const ADMIN_RESOURCE_SIDEBAR_LABELS: Record<string, string> = {
  users: 'users',
  roles: 'roles',
  permissions: 'permissions',
  'audit-logs': 'auditLogs',
  units: 'units',
  categories: 'categories',
  suppliers: 'suppliers',
  products: 'products',
  'membership-requests': 'membershipRequests',
  members: 'members',
  orders: 'orders',
  payments: 'payments',
  'purchase-requests': 'purchaseRequests',
  'capital-shares': 'capitalShares',
  'credit-ledgers': 'creditLedgers',
  'financial-entries': 'financialEntries',
  'supplier-users': 'supplierUsers',
  'kyc-verifications': 'kycVerifications',
  'kyc-documents': 'kycDocuments',
  surpluses: 'surpluses',
  'surplus-distributions': 'surplusDistributions',
  'stock-movements': 'stockMovements',
  notifications: 'notifications',
  'push-devices': 'pushDevices',
  'oauth-identities': 'oauthIdentities',
  'supplier-quotes': 'supplierQuotes',
  'supplier-quote-items': 'supplierQuoteItems',
  'order-items': 'orderItems',
  'purchase-request-items': 'purchaseRequestItems',
}

/**
 * The sort fields each admin list accepts, mirrored from the backend allowlists.
 *
 * The backend refuses a field outside its list with 422 instead of silently
 * falling back, so the frontend offers exactly these choices and never invents
 * one of its own. The email is absent from the user list on purpose: the
 * address is encrypted and its order would be the HMAC order, not the
 * alphabetical one.
 */
export const ADMIN_SORT_FIELDS: Record<string, readonly string[]> = {
  permissions: ['name', 'code', 'updated_at'],
  roles: ['name', 'resource_type', 'created_at', 'updated_at'],
  users: ['display_name', 'created_at'],
  'audit-logs': ['action', 'resource_type', 'created_at'],
}

/**
 * Whether the list searches server side. The permission, role and audit log
 * screens send `q` and the backend resolves it; the user search matches name
 * fragments and the exact email.
 */
export const ADMIN_SEARCHABLE_SLUGS: readonly string[] = [
  'permissions',
  'roles',
  'users',
  'audit-logs',
]

function formatDateTimeLocalValue(value: unknown) {
  if (!value) return ''

  const date = new Date(String(value))
  if (Number.isNaN(date.getTime())) return ''

  const year = date.getFullYear()
  const month = `${date.getMonth() + 1}`.padStart(2, '0')
  const day = `${date.getDate()}`.padStart(2, '0')
  const hours = `${date.getHours()}`.padStart(2, '0')
  const minutes = `${date.getMinutes()}`.padStart(2, '0')

  return `${year}-${month}-${day}T${hours}:${minutes}`
}

function formatDateValue(value: unknown) {
  if (!value) return ''

  const date = new Date(String(value))
  if (Number.isNaN(date.getTime())) return ''

  const year = date.getFullYear()
  const month = `${date.getMonth() + 1}`.padStart(2, '0')
  const day = `${date.getDate()}`.padStart(2, '0')

  return `${year}-${month}-${day}`
}

export function getAdminResourceConfig(slug: string) {
  return ADMIN_RESOURCES.find((resource) => resource.slug === slug)
}

export function createAdminModel(
  config: AdminResourceConfig,
  source: Record<string, any> | null = null,
) {
  const model: Record<string, any> = {}

  for (const field of config.fields) {
    const sourceValue = source?.[field.key]

    if (sourceValue !== undefined && sourceValue !== null) {
      if (field.type === 'json') {
        model[field.key] = JSON.stringify(sourceValue, null, 2)
        continue
      }

      if (field.type === 'checkbox') {
        model[field.key] = Boolean(sourceValue)
        continue
      }

      if (field.type === 'datetime-local') {
        model[field.key] = formatDateTimeLocalValue(sourceValue)
        continue
      }

      if (field.type === 'date') {
        model[field.key] = formatDateValue(sourceValue)
        continue
      }

      model[field.key] = sourceValue
      continue
    }

    if (field.defaultValue !== undefined) {
      model[field.key] = field.defaultValue
      continue
    }

    model[field.key] = field.type === 'checkbox' ? false : ''
  }

  return model
}

export function buildAdminPayload(config: AdminResourceConfig, model: Record<string, any>) {
  const payload: Record<string, any> = {}

  for (const field of config.fields) {
    const raw = model[field.key]

    if (field.type === 'checkbox') {
      payload[field.key] = Boolean(raw)
      continue
    }

    if (raw === '' || raw === undefined || raw === null) {
      continue
    }

    if (field.type === 'number') {
      const parsed = Number(raw)
      payload[field.key] = Number.isNaN(parsed) ? raw : parsed
      continue
    }

    if (field.type === 'decimal') {
      payload[field.key] = String(raw).replace(',', '.')
      continue
    }

    if (field.type === 'json') {
      try {
        payload[field.key] = typeof raw === 'string' ? JSON.parse(raw) : raw
      } catch {
        throw new Error(`Campo JSON invalido: ${field.label}`)
      }
      continue
    }

    if (field.type === 'datetime-local') {
      const parsedDate = new Date(String(raw))
      payload[field.key] = Number.isNaN(parsedDate.getTime())
        ? raw
        : parsedDate.toISOString()
      continue
    }

    payload[field.key] = raw
  }

  return payload
}

export function normalizeResourceResponse(payload: any): Record<string, any>[] {
  if (Array.isArray(payload)) return payload
  if (payload && Array.isArray(payload.data)) return payload.data
  return []
}

/**
 * The audit row fields the dashboard renders: the charts group by action and by
 * day, the activity feed lists the id, the action, the resource and the
 * timestamp. The rest of the row, the changes and metadata documents above all,
 * never reaches a template, so it stays out of the payload the render
 * serializes into the HTML for the browser.
 */
const AUDIT_DASHBOARD_FIELDS = ['id', 'action', 'resource_type', 'created_at']

export function toAuditDashboardPayload(payload: any) {
  if (!payload || typeof payload !== 'object' || Array.isArray(payload)) return payload
  if (!Array.isArray(payload.data)) return payload

  return {
    ...payload,
    data: payload.data.map((row: any) => {
      const trimmed: Record<string, any> = {}
      for (const field of AUDIT_DASHBOARD_FIELDS) {
        if (row && row[field] !== undefined) trimmed[field] = row[field]
      }
      return trimmed
    }),
  }
}

export interface ResourcePaginationMeta {
  page: number
  perPage: number
  total: number
  totalPages: number
  hasNext: boolean
  hasPrev: boolean
}

export const EMPTY_PAGINATION_META: ResourcePaginationMeta = {
  page: 1,
  perPage: 0,
  total: 0,
  totalPages: 1,
  hasNext: false,
  hasPrev: false,
}

export function extractPaginationMeta(payload: any): ResourcePaginationMeta {
  if (!payload || !payload.pagination) return EMPTY_PAGINATION_META
  const meta = payload.pagination
  return {
    page: Number(meta.page ?? 1),
    perPage: Number(meta.per_page ?? meta.perPage ?? 0),
    total: Number(meta.total ?? 0),
    totalPages: Number(meta.total_pages ?? meta.totalPages ?? 1),
    hasNext: Boolean(meta.has_next ?? meta.hasNext ?? false),
    hasPrev: Boolean(meta.has_prev ?? meta.hasPrev ?? false),
  }
}

export function extractResourceItem(payload: any): Record<string, any> | null {
  if (!payload) return null
  if (Array.isArray(payload)) return payload[0] ?? null
  if (payload.data && !Array.isArray(payload.data)) return payload.data
  return payload
}

export function extractResourceId(payload: any) {
  const item = extractResourceItem(payload)
  return item?.id ? String(item.id) : null
}