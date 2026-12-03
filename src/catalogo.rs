use std::{borrow::Cow, path::Path};

use encoding_rs::WINDOWS_1252;

pub struct Producto {
    pub fila: usize,
    pub plu: u32,
    pub campos: csv::StringRecord,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Campo {
    Plu,
    Item,
    Descripcion,
    Precio,
    Tipo,
}

impl Campo {
    pub(crate) const VISIBLES: [Self; 5] = [
        Self::Plu,
        Self::Item,
        Self::Descripcion,
        Self::Precio,
        Self::Tipo,
    ];

    fn indice_csv(self) -> usize {
        match self {
            Self::Plu => 0,
            Self::Item => 1,
            Self::Descripcion => 2,
            Self::Precio => 3,
            Self::Tipo => 11,
        }
    }

    pub(crate) fn valor(self, producto: &Producto) -> &str {
        &producto.campos[self.indice_csv()]
    }

    fn validar(self, valor: &str) -> Result<String, String> {
        if valor.chars().any(char::is_control) {
            return Err("La celda no admite saltos de línea ni caracteres de control.".into());
        }
        match self {
            Self::Plu | Self::Precio => {
                let valor = valor.trim();
                if !valor.is_empty()
                    && valor.bytes().all(|b| b.is_ascii_digit())
                    && let Ok(numero) = valor.parse::<u32>()
                {
                    return Ok(numero.to_string());
                }
                Err(match self {
                    Self::Plu => "Ingresa un PLU entero no negativo, sin separadores.".into(),
                    _ => "Ingresa un precio entero no negativo, sin separadores.".into(),
                })
            }
            Self::Tipo if !matches!(valor, "0" | "1") => {
                Err("Selecciona Por peso o Por unidad.".into())
            }
            _ => Ok(valor.to_owned()),
        }
    }
}

pub fn abrir(ruta: &Path) -> Result<Vec<Producto>, String> {
    let contenido = std::fs::read(ruta).map_err(|e| format!("No se pudo abrir el archivo: {e}"))?;
    leer(&contenido)
}

pub(crate) fn leer(bytes: &[u8]) -> Result<Vec<Producto>, String> {
    let texto = match std::str::from_utf8(bytes) {
        Ok(texto) => Cow::Borrowed(texto.trim_start_matches('\u{feff}')),
        Err(_) => WINDOWS_1252.decode_without_bom_handling(bytes).0,
    };
    let mut csv = csv::Reader::from_reader(texto.as_bytes());
    let cabecera = csv.headers().map_err(|e| e.to_string())?;
    let es_plu = cabecera.get(0).is_some_and(|campo| {
        matches!(
            campo.trim().to_lowercase().as_str(),
            "nº plu" | "n° plu" | "plu_no_1"
        )
    });
    if !es_plu || cabecera.len() != 13 {
        return Err("Se esperaba un CSV de PLU de bServ con 13 columnas.".into());
    }

    let mut productos = Vec::new();
    for (indice, registro) in csv.records().enumerate() {
        let campos = registro.map_err(|e| e.to_string())?;
        let plu = campos[0]
            .trim()
            .parse()
            .map_err(|_| format!("N.º PLU inválido en el registro {}.", indice + 1))?;
        productos.push(Producto {
            fila: indice,
            plu,
            campos,
        });
    }
    productos.sort_by_key(|p| p.plu);
    Ok(productos)
}

pub(crate) fn editar(
    bytes: &[u8],
    original: &Producto,
    campo: Campo,
    valor: &str,
) -> Result<Vec<u8>, String> {
    let valor = campo.validar(valor)?;
    let productos = leer(bytes)?;
    if !productos
        .iter()
        .any(|p| p.fila == original.fila && p.campos == original.campos)
    {
        return Err("La fila cambió en el CSV. Sal del listado y vuelve a abrirlo.".into());
    }
    if campo == Campo::Plu
        && let Ok(nuevo) = valor.parse::<u32>()
        && nuevo != original.plu
        && productos.iter().any(|p| p.plu == nuevo)
    {
        return Err("Ya existe un producto con ese PLU en esta lista.".into());
    }
    if valor == campo.valor(original) {
        return Ok(bytes.to_vec());
    }
    let valor = if !bytes.is_ascii() && std::str::from_utf8(bytes).is_ok() {
        Cow::Borrowed(valor.as_bytes())
    } else {
        let (codificado, _, errores) = WINDOWS_1252.encode(&valor);
        if errores {
            return Err(
                "Ese texto contiene caracteres que el CSV de bServ no puede guardar.".into(),
            );
        }
        codificado
    };

    // Solo se serializa el registro editado; cabecera, otros registros y saltos de línea se copian tal cual.
    let mut lector = csv::Reader::from_reader(bytes);
    let mut registro = csv::ByteRecord::new();
    for _ in 0..=original.fila {
        if !lector
            .read_byte_record(&mut registro)
            .map_err(|e| e.to_string())?
        {
            return Err("No se pudo localizar la fila original en el CSV.".into());
        }
    }
    let mut inicio = registro
        .position()
        .ok_or("No se pudo localizar el inicio del registro.")?
        .byte() as usize;
    let mut fin = lector.position().byte() as usize;
    while inicio < fin && matches!(bytes[inicio], b'\r' | b'\n') {
        inicio += 1;
    }
    while fin > inicio && matches!(bytes[fin - 1], b'\r' | b'\n') {
        fin -= 1;
    }

    let mut escritor = csv::Writer::from_writer(Vec::new());
    escritor
        .write_record(registro.iter().enumerate().map(|(i, celda)| {
            if i == campo.indice_csv() {
                valor.as_ref()
            } else {
                celda
            }
        }))
        .map_err(|e| e.to_string())?;
    let mut fila = escritor.into_inner().map_err(|e| e.to_string())?;
    fila.pop();
    let mut salida = Vec::with_capacity(bytes.len() + fila.len());
    salida.extend_from_slice(&bytes[..inicio]);
    salida.extend(fila);
    salida.extend_from_slice(&bytes[fin..]);
    Ok(salida)
}

#[cfg(test)]
mod pruebas {
    use super::{Campo, abrir, editar, leer};
    use std::path::Path;

    #[test]
    fn ordena_numericamente_y_conserva_item_y_enie() {
        let bytes = b"N\xba PLU,Item,Descripcion,Precio,Peso,Cantidad,Familia,Caducidad,Venta,Extra,Etiqueta,Tipo,Tara\r\n\
                      131,0000000000131,PI\xd1A,3300,0,0,0,0,0,0,0,0,0\r\n\
                      18,0000000000000,\"FRESA, CAJA\",1000,0,0,0,0,0,0,0,1,0\r\n";
        let productos = leer(bytes).unwrap();
        assert_eq!(productos[0].plu, 18);
        assert_eq!(&productos[0].campos[2], "FRESA, CAJA");
        assert_eq!(&productos[0].campos[1], "0000000000000");
        assert_eq!(productos[1].plu, 131);
        assert_eq!(&productos[1].campos[1], "0000000000131");
        assert_eq!(&productos[1].campos[2], "PIÑA");
    }

    #[test]
    fn rechaza_un_csv_que_no_es_de_bserv() {
        assert!(leer(b"codigo,nombre\n1,PAPA\n").is_err());
    }

    #[test]
    fn edita_la_fila_correcta_y_conserva_codificacion_orden_y_lineas() {
        let bytes = b"N\xba PLU,Item,Descripcion,Precio,Peso,Cantidad,Familia,Caducidad,Venta,Extra,Etiqueta,Tipo,Tara\r\n\
                      131,0000000000131,PI\xd1A,3300,0,0,0,0,0,0,0,0,0\r\n\
                      \r\n\
                      18,0000000000000,\"FRESA, CAJA\",1000,0,0,0,0,0,0,0,1,0";
        let productos = leer(bytes).unwrap();
        let cambio = editar(bytes, &productos[0], Campo::Descripcion, "PIÑÓN, BOLSA").unwrap();
        let inicio = bytes.windows(2).position(|v| v == b"18").unwrap();
        assert_eq!(&cambio[..inicio], &bytes[..inicio]);
        assert_eq!(
            &cambio[inicio..],
            b"18,0000000000000,\"PI\xd1\xd3N, BOLSA\",1000,0,0,0,0,0,0,0,1,0"
        );
        let tipo = editar(bytes, &productos[1], Campo::Tipo, "1").unwrap();
        assert_eq!(&leer(&tipo).unwrap()[1].campos[11], "1");
        assert!(tipo.ends_with(&bytes[inicio..]));
        assert!(editar(bytes, &productos[0], Campo::Descripcion, "🧺").is_err());
    }

    #[test]
    fn valida_precio_plu_y_datos_desactualizados() {
        let bytes = "Nº PLU,Item,Descripcion,Precio,Peso,Cantidad,Familia,Caducidad,Venta,Extra,Etiqueta,Tipo,Tara\n\
                     18,0000000000000,FRESA,0,0,0,0,0,0,0,0,1,0\n\
                     131,0000000000131,PIÑA,3300,0,0,0,0,0,0,0,0,0\n".as_bytes();
        let productos = leer(bytes).unwrap();
        assert!(editar(bytes, &productos[0], Campo::Precio, "-1").is_err());
        assert!(editar(bytes, &productos[0], Campo::Plu, "0131").is_err());
        let cambio = editar(bytes, &productos[0], Campo::Plu, "19").unwrap();
        let nuevo = leer(&cambio).unwrap();
        assert_eq!(nuevo[0].plu, 19);
        assert_eq!(Campo::Item.valor(&nuevo[0]), "0000000000000");
        assert!(editar(&cambio, &productos[0], Campo::Precio, "500").is_err());
    }

    #[test]
    fn usa_windows_1252_al_introducir_la_primera_enie_en_un_csv_ascii() {
        let bytes = b"plu_no_1,Item,Descripcion,Precio,Peso,Cantidad,Familia,Caducidad,Venta,Extra,Etiqueta,Tipo,Tara\n\
                      131,0000000000131,PINA,3300,0,0,0,0,0,0,0,0,0\n";
        let productos = leer(bytes).unwrap();
        let cambio = editar(bytes, &productos[0], Campo::Descripcion, "PIÑA").unwrap();
        assert!(cambio.windows(4).any(|campo| campo == b"PI\xd1A"));
    }

    #[test]
    #[ignore = "requiere el CSV de trabajo en la carpeta superior"]
    fn abre_el_listado_de_trabajo() {
        let ruta = Path::new(env!("CARGO_MANIFEST_DIR")).join("../PLU_26-12-01.csv");
        let productos = abrir(&ruta).unwrap();
        assert_eq!(productos.len(), 700);
        assert!(productos.windows(2).all(|p| p[0].plu <= p[1].plu));
        let pina = productos.iter().find(|p| p.plu == 395).unwrap();
        assert_eq!(&pina.campos[1], "0000000000395");
        assert_eq!(&pina.campos[2], "PIÑA");
    }
}
