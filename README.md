# Editor de balanzas

Prototipo de escritorio para Windows. Importa CSV de PLU de bServ como listas de
precios independientes, ordena numéricamente por PLU y permite buscar por código,
Item o descripción. No modifica los CSV originales ni se conecta a balanzas.

## Desarrollo

Requiere Rust estable (edición 2024) y, en Windows, las herramientas de C++ y el
SDK de Windows de Visual Studio Build Tools.

Desde esta carpeta:

```powershell
cargo test
cargo run
```

En **Importar / Exportar**, selecciona `../PLU_26-12-01.csv`, escribe un nombre
y pulsa **Importar listado**. Cambia de catálogo desde **Lista de precios** en
**Productos**: haz doble clic en una lista guardada para abrirla y usa **Salir
del listado** para volver al selector. El editor guarda copias en
`datos/listados` junto al ejecutable y recuerda cuál destacar en
`datos/lista_activa.txt`, sin abrirlo automáticamente. Para respaldar o mover los
listados, copia la carpeta `datos` completa.

Para editar, selecciona una celda y muévete con las flechas. Escribe directamente
para reemplazar el valor; otra flecha confirma el cambio y mueve la selección.
También puedes confirmar con **Enter** o **Tab**, o cancelar con **Esc**. Si
entras con doble clic para corregir texto, izquierda y derecha mueven el cursor.
En **Tipo de venta**, usa doble clic o **Espacio** y elige **Por peso** (`0`) o
**Por unidad** (`1`, llamado «Por pieza» en bTwin). Los cambios confirmados
se guardan solo en la copia local de la lista abierta; la exportación desde la
interfaz y la transmisión siguen pendientes.
