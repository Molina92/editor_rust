use crate::catalogo::{self, Campo, Producto};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

pub(crate) struct Listados {
    datos: PathBuf,
}

impl Listados {
    pub(crate) fn desde_ejecutable() -> Result<Self, String> {
        let exe = std::env::current_exe()
            .map_err(|e| format!("No se pudo localizar el ejecutable: {e}"))?;
        let carpeta = exe
            .parent()
            .ok_or("No se pudo localizar la carpeta del editor.")?;
        Ok(Self {
            datos: carpeta.join("datos"),
        })
    }

    fn carpeta(&self) -> PathBuf {
        self.datos.join("listados")
    }

    pub(crate) fn nombres(&self) -> Result<Vec<String>, String> {
        let entradas = match fs::read_dir(self.carpeta()) {
            Ok(entradas) => entradas,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(format!("No se pudo abrir la carpeta de listados: {e}")),
        };
        let mut nombres = Vec::new();
        for entrada in entradas {
            let entrada = entrada.map_err(|e| format!("No se pudo enumerar los listados: {e}"))?;
            let tipo = entrada
                .file_type()
                .map_err(|e| format!("No se pudo identificar un archivo de listados: {e}"))?;
            let ruta = entrada.path();
            if tipo.is_file()
                && ruta.extension().is_some_and(|ext| ext == "csv")
                && let Some(nombre) = ruta.file_stem().and_then(|p| p.to_str())
                && nombre_listado(nombre).is_ok_and(|valido| valido == nombre)
            {
                nombres.push(nombre.to_owned());
            }
        }
        nombres.sort_by_cached_key(|nombre| nombre.to_lowercase());
        Ok(nombres)
    }

    pub(crate) fn abrir(&self, nombre: &str) -> Result<Vec<Producto>, String> {
        let nombre = nombre_listado(nombre)?;
        catalogo::abrir(&self.carpeta().join(format!("{nombre}.csv")))
    }

    pub(crate) fn editar_producto(
        &self,
        nombre: &str,
        original: &Producto,
        campo: Campo,
        valor: &str,
    ) -> Result<Vec<Producto>, String> {
        let nombre = nombre_listado(nombre)?;
        let ruta = self.carpeta().join(format!("{nombre}.csv"));
        let anterior = fs::read(&ruta).map_err(|e| format!("No se pudo leer el listado: {e}"))?;
        let cambio = catalogo::editar(&anterior, original, campo, valor)?;
        let productos = catalogo::leer(&cambio)?;
        if anterior != cambio {
            guardar(&ruta, &cambio, true)
                .map_err(|e| format!("No se pudo guardar el cambio: {e}"))?;
        }
        Ok(productos)
    }

    pub(crate) fn importar(&self, origen: &Path, nombre: &str) -> Result<String, String> {
        let nombre = nombre_listado(nombre)?;
        let clave = nombre.to_lowercase();
        if self
            .nombres()?
            .iter()
            .any(|previo| previo.to_lowercase() == clave)
        {
            return Err("Ya existe un listado con ese nombre.".into());
        }
        let bytes = fs::read(origen).map_err(|e| format!("No se pudo leer el CSV: {e}"))?;
        catalogo::leer(&bytes)?;
        let carpeta = self.carpeta();
        guardar(&carpeta.join(format!("{nombre}.csv")), &bytes, false).map_err(|e| {
            if e.kind() == io::ErrorKind::AlreadyExists {
                "Ya existe un listado con ese nombre.".into()
            } else {
                format!("No se pudo guardar el listado: {e}")
            }
        })?;
        Ok(nombre.to_owned())
    }

    pub(crate) fn ultima_seleccion(&self) -> Result<Option<String>, String> {
        match fs::read_to_string(self.datos.join("lista_activa.txt")) {
            Ok(nombre) => Ok(Some(nombre)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("No se pudo leer la última selección: {e}")),
        }
    }

    pub(crate) fn recordar(&self, nombre: &str) -> Result<(), String> {
        guardar(
            &self.datos.join("lista_activa.txt"),
            nombre.as_bytes(),
            true,
        )
        .map_err(|e| format!("No se pudo guardar la última selección: {e}"))
    }
}

fn nombre_listado(nombre: &str) -> Result<&str, String> {
    let nombre = nombre.trim();
    if nombre.is_empty() || nombre.chars().count() > 64 {
        return Err("El nombre debe tener entre 1 y 64 caracteres.".into());
    }
    if nombre.ends_with('.')
        || nombre
            .chars()
            .any(|c| c.is_control() || r#"\/:*?"<>|"#.contains(c))
    {
        return Err("Usa un nombre sin caracteres reservados de Windows ni punto final.".into());
    }
    let base = nombre
        .split('.')
        .next()
        .unwrap_or(nombre)
        .trim_end()
        .to_uppercase();
    let puerto_reservado = ["COM", "LPT"].iter().any(|prefijo| {
        base.strip_prefix(prefijo).is_some_and(|s| {
            matches!(
                s,
                "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
            )
        })
    });
    if matches!(
        base.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || puerto_reservado
    {
        return Err("Windows reserva ese nombre. Elige otro para el listado.".into());
    }
    Ok(nombre)
}

fn guardar(destino: &Path, bytes: &[u8], reemplazar: bool) -> io::Result<()> {
    let carpeta = destino.parent().ok_or(io::ErrorKind::InvalidInput)?;
    fs::create_dir_all(carpeta)?;
    let mut temporal = NamedTempFile::new_in(carpeta)?;
    temporal.write_all(bytes)?;
    temporal.as_file().sync_all()?;
    if reemplazar {
        temporal.persist(destino)?;
    } else {
        temporal.persist_noclobber(destino)?;
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const CABECERA: &str = "Nº PLU,Item,Descripcion,Precio,Peso,Cantidad,Familia,Caducidad,Venta,Extra,Etiqueta,Tipo,Tara\r\n";

    fn csv(precio: u32) -> String {
        format!("{CABECERA}949,0000000000949,PIÑA,{precio},0,0,0,0,0,0,0,1,0\r\n")
    }

    #[test]
    fn el_mismo_plu_conserva_precios_distintos_y_restaura_la_ultima_lista() {
        let dir = tempfile::tempdir().unwrap();
        let origen = dir.path().join("origen.csv");
        let datos = dir.path().join("datos");
        let listas = Listados {
            datos: datos.clone(),
        };
        fs::write(&origen, csv(1000)).unwrap();
        listas.importar(&origen, "Codigos Principal").unwrap();
        fs::write(&origen, csv(2000)).unwrap();
        listas.importar(&origen, "Codigos Sucursal").unwrap();
        listas.recordar("Codigos Principal").unwrap();
        listas.recordar("Codigos Sucursal").unwrap();
        assert_eq!(fs::read_to_string(&origen).unwrap(), csv(2000));
        fs::remove_file(origen).unwrap();

        let reabierto = Listados { datos };
        assert_eq!(
            reabierto.nombres().unwrap(),
            ["Codigos Principal", "Codigos Sucursal"]
        );
        assert_eq!(
            reabierto.ultima_seleccion().unwrap().as_deref(),
            Some("Codigos Sucursal")
        );
        assert_eq!(
            &reabierto.abrir("Codigos Principal").unwrap()[0].campos[3],
            "1000"
        );
        assert_eq!(
            &reabierto.abrir("Codigos Sucursal").unwrap()[0].campos[3],
            "2000"
        );
    }

    #[test]
    fn no_sobrescribe_un_listado_aunque_cambien_las_mayusculas() {
        let dir = tempfile::tempdir().unwrap();
        let origen = dir.path().join("origen.csv");
        let listas = Listados {
            datos: dir.path().join("datos"),
        };
        fs::write(&origen, csv(1000)).unwrap();
        listas.importar(&origen, "Principal").unwrap();
        fs::write(&origen, csv(2000)).unwrap();
        assert!(listas.importar(&origen, "principal").is_err());
        assert_eq!(&listas.abrir("Principal").unwrap()[0].campos[3], "1000");
    }

    #[test]
    fn editar_un_precio_no_modifica_el_origen_ni_otra_lista() {
        let dir = tempfile::tempdir().unwrap();
        let origen = dir.path().join("origen.csv");
        let listas = Listados {
            datos: dir.path().join("datos"),
        };
        let csv_original = csv(1000);
        fs::write(&origen, &csv_original).unwrap();
        listas.importar(&origen, "Principal").unwrap();
        listas.importar(&origen, "Sucursal").unwrap();
        let productos = listas.abrir("Principal").unwrap();
        listas
            .editar_producto("Principal", &productos[0], Campo::Precio, "2200")
            .unwrap();

        assert_eq!(&listas.abrir("Principal").unwrap()[0].campos[3], "2200");
        assert_eq!(&listas.abrir("Sucursal").unwrap()[0].campos[3], "1000");
        assert_eq!(fs::read_to_string(origen).unwrap(), csv_original);
    }

    #[test]
    fn rechaza_nombres_inseguros_y_no_guarda_un_csv_invalido() {
        for nombre in ["", "../fuera", "ruta\\lista", "CON.txt", "LPT²", "lista."] {
            assert!(nombre_listado(nombre).is_err(), "{nombre}");
        }
        let dir = tempfile::tempdir().unwrap();
        let origen = dir.path().join("origen.csv");
        fs::write(&origen, b"codigo,nombre\n1,PAPA\n").unwrap();
        let listas = Listados {
            datos: dir.path().join("datos"),
        };
        assert!(listas.importar(&origen, "Inválido").is_err());
        assert!(listas.nombres().unwrap().is_empty());
    }
}
