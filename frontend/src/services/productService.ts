export interface Product {
  id: string
  codigo: string | null
  nombre: string
  descripcion: string
  precio: number
  etiquetas: string[]
}

export type ProductInput = Omit<Product, 'id'>

const API_BASE_URL = `http://${window.location.hostname}:8080/api`
const API_URL = `${API_BASE_URL}/productos`
const ETIQUETAS_API_URL = `${API_BASE_URL}/etiquetas`
const BACKUP_API_URL = `${API_BASE_URL}/respaldo`

async function errorDeRespuesta(response: Response, mensajePredeterminado: string): Promise<string> {
  const cuerpo: unknown = await response.json().catch(() => null)
  if (
    typeof cuerpo === 'object'
    && cuerpo !== null
    && 'error' in cuerpo
    && typeof cuerpo.error === 'string'
  ) {
    return cuerpo.error
  }

  return mensajePredeterminado
}

export async function loadProducts(): Promise<Product[]> {
  const response = await fetch(API_URL)
  if (!response.ok) {
    throw new Error(await errorDeRespuesta(response, 'Error al cargar datos'))
  }

  return response.json()
}

export async function loadTags(): Promise<string[]> {
  const response = await fetch(ETIQUETAS_API_URL)
  if (!response.ok) {
    throw new Error(await errorDeRespuesta(response, 'Error al cargar etiquetas'))
  }

  return response.json()
}

export async function createTag(nombre: string): Promise<string[]> {
  const response = await fetch(ETIQUETAS_API_URL, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ nombre }),
  })

  if (!response.ok) {
    throw new Error(await errorDeRespuesta(response, 'Error al guardar etiqueta'))
  }

  return response.json()
}

export async function downloadBackup(): Promise<Blob> {
  const response = await fetch(BACKUP_API_URL)
  if (!response.ok) {
    throw new Error(await errorDeRespuesta(response, 'Error al crear el respaldo'))
  }

  return response.blob()
}

export async function restoreBackup(respaldo: unknown): Promise<void> {
  const response = await fetch(`${BACKUP_API_URL}/restaurar`, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(respaldo),
  })

  if (!response.ok) {
    throw new Error(await errorDeRespuesta(response, 'El respaldo no es válido o no se pudo restaurar'))
  }
}

export async function createProduct(product: ProductInput): Promise<Product[]> {
  const response = await fetch(API_URL, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(product),
  })

  if (!response.ok) {
    throw new Error(await errorDeRespuesta(response, 'Error al guardar producto'))
  }

  return response.json()
}

export async function updateProduct(id: string, product: ProductInput): Promise<Product[]> {
  const response = await fetch(`${API_URL}/${encodeURIComponent(id)}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(product),
  })

  if (!response.ok) {
    throw new Error(await errorDeRespuesta(response, 'Error al actualizar producto'))
  }

  return response.json()
}

export async function deleteProduct(id: string): Promise<Product[]> {
  const response = await fetch(`${API_URL}/${encodeURIComponent(id)}`, {
    method: 'DELETE',
  })

  if (!response.ok) {
    throw new Error(await errorDeRespuesta(response, 'Error al eliminar producto'))
  }

  return response.json()
}

export function findProductByCode(products: Product[], codigo: string): Product | undefined {
  return products.find((product) => product.codigo === codigo)
}
