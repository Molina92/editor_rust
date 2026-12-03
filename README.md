# Editor de balanzas

Prototipo de escritorio para Windows. Abre un CSV de PLU de bServ en modo de solo
lectura, ordena numéricamente por PLU y permite buscar por código, Item o descripción.
No modifica archivos ni se conecta a balanzas.

## Desarrollo

Requiere Rust estable (edición 2024) y, en Windows, las herramientas de C++ y el
SDK de Windows de Visual Studio Build Tools.

Desde esta carpeta:

```powershell
cargo test
cargo run
```

En **Productos → Abrir CSV** se puede abrir `../PLU_26-12-01.csv` para probar la
interfaz con un listado real. El siguiente paso es edición directa por celdas y
guardado local. La transmisión quedará separada de la edición.
