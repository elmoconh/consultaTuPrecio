<template>
  <div class="container">
    <h1>Escáner de Productos</h1>
    <div id="reader"></div>
    <div id="result" :style="{ color: resultColor }">{{ resultText }}</div>

    <div v-if="scannedProduct" class="data-container">
      <h3>{{ scannedProduct.nombre }}</h3>
      <img v-if="scannedProduct.foto" :src="scannedProduct.foto" :alt="scannedProduct.nombre" class="product-image" />
      <p><strong>Código:</strong> {{ scannedProduct.codigo }}</p>
      <p><strong>Descripción:</strong> {{ scannedProduct.descripcion }}</p>
      <p><strong>Precio:</strong> ${{ scannedProduct.precio }}</p>
      <div class="button-group">
        <button type="button" class="btn-delete" @click="eliminarProducto(scannedProduct.codigo)">Eliminar</button>
      </div>
    </div>

    <div v-else-if="pendingCode" class="data-container">
      <p style="color: #dc3545;">No hay datos para este código</p>
      <button type="button" class="btn-add" @click="agregarProductoNuevo(pendingCode)">Agregar Producto</button>
    </div>

    <div v-if="modalOpen" class="modal" @click.self="cerrarModal">
      <div class="modal-content">
        <span class="close" @click="cerrarModal">&times;</span>
        <h2>Agregar Nuevo Producto</h2>
        <form @submit.prevent="guardarProducto">
          <input v-model="form.codigo" type="text" placeholder="Código" required>
          <input v-model="form.nombre" type="text" placeholder="Nombre" required>
          <input v-model="form.descripcion" type="text" placeholder="Descripción" required>
          <input v-model.number="form.precio" type="number" placeholder="Precio" required>
          <input v-model="form.foto" type="text" placeholder="URL de la foto" required>
          <button type="submit">Guardar Producto</button>
        </form>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { createProduct, deleteProduct, findProductByCode, loadProducts, type Product } from '@/services/productService'

const productosData = ref<Product[]>([])
const scannedProduct = ref<Product | null>(null)
const pendingCode = ref<string | null>(null)
const resultText = ref('Esperando código...')
const resultColor = ref('#903131')
const modalOpen = ref(false)
const form = ref({
  codigo: '',
  nombre: '',
  descripcion: '',
  precio: 0,
  foto: '',
})

async function cargarDatos() {
  try {
    productosData.value = await loadProducts()
  } catch (error) {
    console.error('Error al cargar datos:', error)
    alert('Error: No se puede conectar al backend.')
  }
}

function buscarProducto(codigo: string) {
  return findProductByCode(productosData.value, codigo)
}

function agregarProductoNuevo(codigo: string) {
  form.value.codigo = codigo
  modalOpen.value = true
}

function cerrarModal() {
  modalOpen.value = false
  form.value = {
    codigo: '',
    nombre: '',
    descripcion: '',
    precio: 0,
    foto: '',
  }
}

async function guardarProducto() {
  const nuevoProducto: Product = {
    ...form.value,
    precio: Number(form.value.precio),
  }

  try {
    productosData.value = await createProduct(nuevoProducto)
    scannedProduct.value = null
    pendingCode.value = null
    cerrarModal()
    alert('Producto agregado correctamente')
  } catch (error) {
    console.error('Error:', error)
    alert('Error al agregar producto')
  }
}

async function eliminarProducto(codigo: string) {
  if (!confirm('¿Estás seguro de que quieres eliminar este producto?')) return

  try {
    productosData.value = await deleteProduct(codigo)
    scannedProduct.value = null
    pendingCode.value = null
    resultText.value = 'Producto eliminado'
    resultColor.value = '#903131'
    alert('Producto eliminado correctamente')
  } catch (error) {
    console.error('Error:', error)
    alert('Error al eliminar producto')
  }
}

function inicializarScanner() {
  const reader = document.getElementById('reader')
  if (!reader) {
    window.setTimeout(inicializarScanner, 100)
    return
  }

  const html5QrcodeScanner = new Html5QrcodeScanner('reader', {
    fps: 10,
    qrbox: { width: 300, height: 150 },
    rememberLastUsedCamera: true,
    aspectRatio: 1.777778,
  })

  html5QrcodeScanner.render((decodedText: string) => {
    const producto = buscarProducto(decodedText)

    if (producto) {
      scannedProduct.value = producto
      pendingCode.value = null
      resultText.value = `✓ Código encontrado: ${producto.codigo}`
      resultColor.value = '#28a745'
    } else {
      scannedProduct.value = null
      pendingCode.value = decodedText
      resultText.value = `✗ Código no encontrado: ${decodedText}`
      resultColor.value = '#dc3545'
    }
  }, () => {
    // Errores de lectura comunes
  })
}

onMounted(async () => {
  await cargarDatos()
  inicializarScanner()
})
</script>

<style scoped>
.container {
    max-width: 900px;
    margin: 0 auto;
    padding: 20px;
    font-family: Arial, sans-serif;
}

h1 {
    text-align: center;
    color: #333;
    margin-bottom: 30px;
}

#reader {
    width: 100%;
    height: 500px;
    margin-bottom: 20px;
    border-radius: 8px;
    overflow: hidden;
    box-shadow: 0 4px 15px rgba(0, 0, 0, 0.2);
    background: #000;
}

#result {
    padding: 15px;
    margin-bottom: 20px;
    border-radius: 8px;
    text-align: center;
    font-weight: bold;
    color: #903131;
    background-color: #f0f0f0;
}

.data-container {
    margin-top: 30px;
    padding: 20px;
    background: black;
    border-radius: 8px;
    box-shadow: 0 4px 10px rgba(0, 0, 0, 0.1);
}

.button-group {
    display: flex;
    gap: 10px;
    margin-top: 15px;
}

.button-group button {
    flex: 1;
    padding: 10px;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    transition: opacity 0.3s;
}

.button-group button:hover {
    opacity: 0.8;
}

/* Estilos del Modal */
.modal {
    position: fixed;
    z-index: 1000;
    left: 0;
    top: 0;
    width: 100%;
    height: 100%;
    background-color: rgba(0, 0, 0, 0.5);
}

.modal-content {
    background-color: white;
    margin: 10% auto;
    padding: 30px;
    border-radius: 8px;

    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.3);
}

.close {
    float: right;
    font-size: 28px;
    font-weight: bold;
    color: #aaa;
    cursor: pointer;
}

.close:hover {
    color: #000;
}

.modal-content h2 {
    margin-top: 0;
    margin-bottom: 20px;
    color: #333;
}

.modal-content form {
    display: flex;
    flex-direction: column;
    gap: 15px;
}

.modal-content input {
    padding: 12px;
    border: 1px solid #ddd;
    border-radius: 5px;
    font-size: 14px;
}

.modal-content input:focus {
    outline: none;
    border-color: #007bff;
    box-shadow: 0 0 5px rgba(0, 123, 255, 0.5);
}

.modal-content button {
    padding: 12px;
    background-color: #007bff;
    color: black;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    font-size: 16px;
    transition: background-color 0.3s;
}

.modal-content button:hover {
    background-color: #0056b3;
}

@media (max-width: 600px) {
    .container {
        padding: 10px;
    }

    .modal-content {
        width: 95%;
        margin: 20% auto;
    }
}
</style>