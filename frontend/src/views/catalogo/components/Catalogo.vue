<template>
  <div class="catalogo-container">
    <h1>Catálogo de Productos</h1>
    <button class="btn-agregar" @click="abrirModalNuevoProducto">+ Agregar Producto</button>

    <div class="tabla-responsiva">
      <table class="tabla-productos">
        <thead>
          <tr>
            <th>Código</th>
            <th>Nombre</th>
            <th>Descripción</th>
            <th>Precio</th>
            <th>Foto</th>
            <th>Acciones</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="producto in productosData" :key="producto.codigo">
            <td>{{ producto.codigo }}</td>
            <td>{{ producto.nombre }}</td>
            <td>{{ producto.descripcion }}</td>
            <td>${{ producto.precio }}</td>
            <td>
              <img v-if="producto.foto" :src="producto.foto" :alt="producto.nombre" class="thumb-foto" />
              <span v-else>Sin foto</span>
            </td>
            <td class="acciones">
              <button class="btn-editar" @click="editarProducto(producto.codigo)">Editar</button>
              <button class="btn-eliminar" @click="eliminarProductoCatalogo(producto.codigo)">Eliminar</button>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-if="isModalOpen" class="modal" @click.self="cerrarModalProducto">
      <div class="modal-content">
        <span class="close" @click="cerrarModalProducto">&times;</span>
        <h2>{{ codigoEditando ? 'Editar Producto' : 'Agregar Nuevo Producto' }}</h2>
        <form @submit.prevent="guardarProductoCatalogo">
          <input v-model="form.codigo" type="text" placeholder="Código" required :readonly="Boolean(codigoEditando)">
          <input v-model="form.nombre" type="text" placeholder="Nombre" required>
          <input v-model="form.descripcion" type="text" placeholder="Descripción" required>
          <input v-model.number="form.precio" type="number" placeholder="Precio" required>
          <input v-model="form.foto" type="text" placeholder="URL de la foto" required>
          <button type="submit">{{ codigoEditando ? 'Actualizar Producto' : 'Guardar Producto' }}</button>
        </form>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { createProduct, deleteProduct, loadProducts, updateProduct, type Product } from '@/services/productService'

const productosData = ref<Product[]>([])
const codigoEditando = ref<string | null>(null)
const isModalOpen = ref(false)
const form = ref({
  codigo: '',
  nombre: '',
  descripcion: '',
  precio: 0,
  foto: '',
})

function resetForm() {
  form.value = {
    codigo: '',
    nombre: '',
    descripcion: '',
    precio: 0,
    foto: '',
  }
}

async function cargarDatosCatalogo() {
  try {
    productosData.value = await loadProducts()
  } catch (error) {
    console.error('Error al cargar datos:', error)
    alert('Error: No se puede conectar al backend.')
  }
}

function abrirModalNuevoProducto() {
  codigoEditando.value = null
  resetForm()
  isModalOpen.value = true
}

function editarProducto(codigo: string) {
  const producto = productosData.value.find((p) => p.codigo === codigo)
  if (!producto) return

  codigoEditando.value = codigo
  form.value = { ...producto }
  isModalOpen.value = true
}

function cerrarModalProducto() {
  isModalOpen.value = false
  codigoEditando.value = null
  resetForm()
}

async function guardarProductoCatalogo() {
  const producto: Product = {
    ...form.value,
    precio: Number(form.value.precio),
  }

  try {
    if (codigoEditando.value) {
      productosData.value = await updateProduct(codigoEditando.value, producto)
    } else {
      productosData.value = await createProduct(producto)
    }

    cerrarModalProducto()
    alert(codigoEditando.value ? 'Producto actualizado' : 'Producto agregado')
  } catch (error) {
    console.error('Error:', error)
    alert('Error al guardar producto')
  }
}

async function eliminarProductoCatalogo(codigo: string) {
  if (!confirm('¿Estás seguro de que quieres eliminar este producto?')) return

  try {
    productosData.value = await deleteProduct(codigo)
    alert('Producto eliminado')
  } catch (error) {
    console.error('Error:', error)
    alert('Error al eliminar producto')
  }
}

onMounted(async () => {
  await cargarDatosCatalogo()
})
</script>

<style>
/* ==========================================
   1. FONDO GLOBAL Y CONTENEDORES
   ========================================== */


.catalogo-container {
    max-width: 1000px;
    height: 100%;
    margin: 0 auto;
    padding: 20px;
    color: #333;
    font-family: Arial, sans-serif;
    background-color: #ffffff;
}

h1 {
    text-align: center;
    color: #333;
    margin-bottom: 30px;
}

/* ==========================================
   2. BOTONES GENERALES
   ========================================== */
.btn-agregar {
    background-color: #28a745;
    color: white;
    padding: 12px 20px;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    font-size: 16px;
    margin-bottom: 20px;
    transition: background-color 0.3s;
}

.btn-agregar:hover {
    background-color: #218838;
}

.btn-editar,
.btn-eliminar {
    padding: 10px 15px;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    transition: opacity 0.3s;
    width: 100%;
}

.btn-editar {
    background-color: #007bff;
    color: white;
}

.btn-editar:hover {
    opacity: 0.8;
}

.btn-eliminar {
    background-color: #dc3545;
    color: white;
}

.btn-eliminar:hover {
    opacity: 0.8;
}

/* ==========================================
   3. TABLA DE PRODUCTOS (BORDES SUAVES)
   ========================================== */
.tabla-responsiva {
    overflow-x: auto;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.05);
    border-radius: 8px;
    width: 100%;
    border: 1px solid #dee2e6;
}

.tabla-productos {
    width: 100%;
    border-collapse: collapse;
    background: white;
}

.tabla-productos thead {
    background-color: #f8f9fa;
}

/* Forzamos bordes limpios y visibles en celdas inyectadas dinámicamente */
.tabla-productos th,
.tabla-productos td {
    border: 1px solid #dee2e6 !important; 
    padding: 15px;
    vertical-align: middle;
}

.tabla-productos th {
    text-align: left;
    font-weight: bold;
    color: #495057;
}

.tabla-productos tbody tr:hover {
    background-color: #f8f9fa;
}

/* Control de las miniaturas de imágenes */
.thumb-foto {
    width: 100px;
    height: 100px;
    border-radius: 5px;
    object-fit: cover;
    display: block;
    margin: 0 auto;
}

.acciones {
    display: flex;
    flex-direction: column;
    gap: 8px;
    min-width: 120px;
    justify-content: center;
}

/* ==========================================
   4. MODALES Y FORMULARIOS
   ========================================== */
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
    width: 90%;
    max-width: 500px;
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

.modal-content button[type="submit"] {
    padding: 12px;
    background-color: #007bff;
    color: white;
    border: none;
    border-radius: 5px;
    cursor: pointer;
    font-weight: bold;
    font-size: 16px;
    transition: background-color 0.3s;
}

.modal-content button[type="submit"]:hover {
    background-color: #0056b3;
}

.preview-img {
    width: 100%;
    height: 50%;
    object-fit: cover;
    border-radius: 5px;
    margin-top: 10px;
    margin-bottom: 10px;
}

/* ==========================================
   5. RESPONSIVE (PANTALLAS PEQUEÑAS)
   ========================================== */
@media (max-width: 600px) {
    .catalogo-container {
        padding: 10px;
    }

    .tabla-productos th,
    .tabla-productos td {
        padding: 10px;
        font-size: 12px;
    }

    .modal-content {
        width: 95%;
        margin: 20% auto;
    }
}
</style>