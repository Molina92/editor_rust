use std::{borrow::Cow, path::Path};

use encoding_rs::WINDOWS_1252;

pub struct Producto {
    pub plu: u32,
    pub campos: csv::StringRecord,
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
        productos.push(Producto { plu, campos });
    }
    productos.sort_by_key(|p| p.plu);
    Ok(productos)
}

#[cfg(test)]
mod pruebas {
    use super::{abrir, leer};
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
