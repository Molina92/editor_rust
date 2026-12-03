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

La tabla sigue siendo de solo lectura. La edición por celdas, la exportación
desde la interfaz y la transmisión quedan para etapas posteriores.
