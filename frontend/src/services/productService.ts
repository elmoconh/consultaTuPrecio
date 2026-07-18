export interface Product {
  codigo: string
  nombre: string
  descripcion: string
  precio: number
  foto: string
}


const API_URL = `http://${window.location.hostname}:8080/api/productos`


export async function loadProducts(): Promise<Product[]> {
  const response = await fetch(API_URL)
  if (!response.ok) {
    throw new Error('Error al cargar datos')
  }

  return response.json()
}

export async function createProduct(product: Product): Promise<Product[]> {
  const response = await fetch(API_URL, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(product),
  })

  if (!response.ok) {
    throw new Error('Error al guardar producto')
  }

  return response.json()
}

export async function updateProduct(codigo: string, product: Product): Promise<Product[]> {
  const response = await fetch(`${API_URL}/${codigo}`, {
    method: 'PUT',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(product),
  })

  if (!response.ok) {
    throw new Error('Error al actualizar producto')
  }

  return response.json()
}

export async function deleteProduct(codigo: string): Promise<Product[]> {
  const response = await fetch(`${API_URL}/${codigo}`, {
    method: 'DELETE',
  })

  if (!response.ok) {
    throw new Error('Error al eliminar producto')
  }

  return response.json()
}

export function findProductByCode(products: Product[], codigo: string): Product | undefined {
  return products.find((product) => product.codigo === codigo)
}
