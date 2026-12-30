// =========================================================================
// BLOQUE 1: Importaciones y tipos de evaluacion
// =========================================================================

use std::collections::HashMap;

/// Resultado de evaluar un bloque comb en un tick
pub struct ResultadoEval {
    pub salidas: HashMap<String, u8>,
    pub errores: Vec<String>,
}

// =========================================================================
// BLOQUE 2: Extraccion del bloque comb y sentencias
// =========================================================================

/// Extrae el interior de `comb { ... }` del codigo .beh
pub fn extraer_bloque_comb(
    codigo: &str,
) -> Result<String, String> {
    let codigo_sin_comentarios = codigo
        .lines()
        .map(|linea| linea.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    let pos_comb = codigo_sin_comentarios
        .match_indices("comb")
        .find_map(|(posicion, _)| {
            let antes = codigo_sin_comentarios[..posicion]
                .chars()
                .next_back();
            let despues = codigo_sin_comentarios[posicion + 4..]
                .chars()
                .next();
            let es_identificador = |caracter: char| {
                caracter.is_ascii_alphanumeric() || caracter == '_'
            };
            if antes.is_some_and(es_identificador)
                || despues.is_some_and(es_identificador)
            {
                None
            } else {
                Some(posicion)
            }
        })
        .ok_or_else(|| "No se encontro 'comb'".to_string())?;
    let desde_comb = &codigo_sin_comentarios[pos_comb + 4..];
    let espacios = desde_comb.len() - desde_comb.trim_start().len();
    let despues_espacios = &desde_comb[espacios..];
    if !despues_espacios.starts_with('{') {
        return Err("No se encontro '{' tras comb".to_string());
    }

    let inicio_cuerpo = pos_comb + 4 + espacios + 1;
    let resto = &codigo_sin_comentarios[inicio_cuerpo..];
    let mut profundidad = 1usize;
    for (indice, byte) in resto.bytes().enumerate() {
        match byte {
            b'{' => profundidad += 1,
            b'}' => {
                profundidad -= 1;
                if profundidad == 0 {
                    return Ok(resto[..indice].trim().to_string());
                }
            }
            _ => {}
        }
    }

    Err("Falta '}' de cierre en comb".to_string())
}

// =========================================================================
// BLOQUE 3: Evaluador de expresiones booleanas (0/1, !, &, ^, |, ())
// =========================================================================

struct ParserExpr<'a> {
    src: &'a [u8],
    pos: usize,
    vars: &'a HashMap<String, u8>,
}

impl<'a> ParserExpr<'a> {
    fn saltar_espacios(&mut self) {
        while self.pos < self.src.len() {
            let b = self.src[self.pos];
            if b.is_ascii_whitespace() {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn parse_or(&mut self) -> Result<u8, String> {
        let mut val = self.parse_xor()?;
        loop {
            self.saltar_espacios();
            if self.pos < self.src.len()
                && self.src[self.pos] == b'|'
            {
                self.pos += 1;
                let rhs = self.parse_xor()?;
                val = val | rhs;
            } else {
                break;
            }
        }
        Ok(val)
    }

    fn parse_xor(&mut self) -> Result<u8, String> {
        let mut val = self.parse_and()?;
        loop {
            self.saltar_espacios();
            if self.pos < self.src.len()
                && self.src[self.pos] == b'^'
            {
                self.pos += 1;
                let rhs = self.parse_and()?;
                val = val ^ rhs;
            } else {
                break;
            }
        }
        Ok(val)
    }

    fn parse_and(&mut self) -> Result<u8, String> {
        let mut val = self.parse_unario()?;
        loop {
            self.saltar_espacios();
            if self.pos < self.src.len()
                && self.src[self.pos] == b'&'
            {
                self.pos += 1;
                let rhs = self.parse_unario()?;
                val = val & rhs;
            } else {
                break;
            }
        }
        Ok(val)
    }

    fn parse_unario(&mut self) -> Result<u8, String> {
        self.saltar_espacios();
        if self.pos < self.src.len()
            && self.src[self.pos] == b'!'
        {
            self.pos += 1;
            let v = self.parse_unario()?;
            let out = if v == 0 { 1 } else { 0 };
            return Ok(out);
        }
        self.parse_primario()
    }

    fn parse_primario(&mut self) -> Result<u8, String> {
        self.saltar_espacios();
        if self.pos >= self.src.len() {
            return Err("Expresion vacia".to_string());
        }

        let b = self.src[self.pos];
        if b == b'(' {
            self.pos += 1;
            let val = self.parse_or()?;
            self.saltar_espacios();
            if self.pos >= self.src.len()
                || self.src[self.pos] != b')'
            {
                return Err("Falta ')'".to_string());
            }
            self.pos += 1;
            return Ok(val);
        }

        if b == b'0' || b == b'1' {
            self.pos += 1;
            let val = if b == b'1' { 1 } else { 0 };
            return Ok(val);
        }

        if b.is_ascii_alphanumeric() || b == b'_' {
            let ini = self.pos;
            while self.pos < self.src.len() {
                let c = self.src[self.pos];
                if c.is_ascii_alphanumeric() || c == b'_' {
                    self.pos += 1;
                } else {
                    break;
                }
            }
            let nombre = std::str::from_utf8(&self.src[ini..self.pos])
                .unwrap_or("");
            let valor = self.vars.get(nombre).copied();
            match valor {
                Some(v) => return Ok(v),
                None => {
                    let msg = format!("Senal desconocida: {}", nombre);
                    return Err(msg);
                }
            }
        }

        let msg = format!("Token inesperado en expr: {}", b as char);
        Err(msg)
    }
}

/// Evalua una expresion booleana sobre el mapa de senales
pub fn evaluar_expr(
    expr: &str,
    vars: &HashMap<String, u8>,
) -> Result<u8, String> {
    let mut parser = ParserExpr {
        src: expr.as_bytes(),
        pos: 0,
        vars,
    };
    let val = parser.parse_or()?;
    parser.saltar_espacios();
    if parser.pos != parser.src.len() {
        return Err("Sobran caracteres en expr".to_string());
    }
    let norm = if val != 0 { 1 } else { 0 };
    Ok(norm)
}

// =========================================================================
// BLOQUE 4: Evaluacion completa del chip conductual
// =========================================================================

/// Evalua todas las asignaciones `SALIDA = EXPR;` de comb
pub fn evaluar_comb(
    codigo: &str,
    entradas: &HashMap<String, u8>,
    salidas_validas: &[String],
) -> ResultadoEval {
    let mut salidas: HashMap<String, u8> = HashMap::new();
    let mut errores: Vec<String> = Vec::new();
    let mut vars = entradas.clone();

    let cuerpo = match extraer_bloque_comb(codigo) {
        Ok(c) => c,
        Err(e) => {
            errores.push(e);
            return ResultadoEval { salidas, errores };
        }
    };

    for linea_raw in cuerpo.lines() {
        let linea = linea_raw.trim();
        if linea.is_empty() || linea.starts_with("//") {
            continue;
        }
        let sin_punto = linea.trim_end_matches(';').trim();
        let partes: Vec<&str> = sin_punto.splitn(2, '=').collect();
        if partes.len() != 2 {
            let msg = format!("Sentencia invalida: {}", linea);
            errores.push(msg);
            continue;
        }

        let destino = partes[0].trim();
        let expr = partes[1].trim();
        let es_valida = salidas_validas.iter().any(|s| s == destino);
        if !es_valida {
            let msg = format!("Salida no declarada: {}", destino);
            errores.push(msg);
            continue;
        }

        match evaluar_expr(expr, &vars) {
            Ok(v) => {
                salidas.insert(destino.to_string(), v);
                vars.insert(destino.to_string(), v);
            }
            Err(e) => {
                let msg = format!("Error en {}: {}", destino, e);
                errores.push(msg);
            }
        }
    }

    ResultadoEval { salidas, errores }
}

/// Valida bloques `comb` y declaraciones de memoria con sus señales y salidas.
pub fn validar_comb(
    codigo: &str,
    entradas_validas: &[String],
    salidas_validas: &[String],
) -> Vec<String> {
    let memoria = match crate::formato_chp::parsear_memoria_beh(
        codigo,
        entradas_validas,
        salidas_validas,
    ) {
        Ok(memoria) => memoria,
        Err(error) => return vec![error],
    };
    let salidas_memoria = memoria
        .as_ref()
        .map(|config| config.salidas.as_slice())
        .unwrap_or(&[]);
    let tiene_comb = codigo.lines().any(|linea| {
        linea
            .split("//")
            .next()
            .unwrap_or("")
            .trim_start()
            .starts_with("comb")
    });

    if !tiene_comb && memoria.is_some() {
        let mut errores = Vec::new();
        if salidas_validas.is_empty() {
            errores.push(
                "No hay salidas declaradas para validar memory".to_string(),
            );
        }
        for nom_out in salidas_validas {
            if !salidas_memoria.iter().any(|salida| salida == nom_out) {
                errores.push(format!(
                    "Salida sin asignar en memory: {}",
                    nom_out
                ));
            }
        }
        return errores;
    }

    let mut vars_prueba: HashMap<String, u8> = HashMap::new();
    for nom in entradas_validas {
        vars_prueba.insert(nom.clone(), 0);
    }
    for nom in salidas_memoria {
        vars_prueba.insert(nom.clone(), 0);
    }

    let res = evaluar_comb(codigo, &vars_prueba, salidas_validas);
    let mut errores = res.errores;

    if salidas_validas.is_empty() {
        errores.push(
            "No hay salidas declaradas para validar el bloque comb".to_string(),
        );
    } else {
        for nom_out in salidas_validas {
            let asignada_por_memoria = salidas_memoria
                .iter()
                .any(|salida| salida == nom_out);
            if !res.salidas.contains_key(nom_out)
                && !asignada_por_memoria
            {
                errores.push(format!(
                    "Salida sin asignar en comb: {}",
                    nom_out
                ));
            }
        }
    }

    errores
}

// =========================================================================
// BLOQUE 5: Ayuda grafica para marco interior de chip conductual
// =========================================================================

/// Calcula los rectangulos (x, y, w, h) de un marco negro interior
pub fn rects_marco_interior(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    grosor: f32,
    margen: f32,
) -> [(f32, f32, f32, f32); 4] {
    let ix = x + margen;
    let iy = y + margen;
    let iw = (w - margen * 2.0).max(0.0);
    let ih = (h - margen * 2.0).max(0.0);
    let g = grosor.min(iw * 0.5).min(ih * 0.5);

    let top = (ix, iy, iw, g);
    let bottom = (ix, iy + ih - g, iw, g);
    let left = (ix, iy + g, g, (ih - g * 2.0).max(0.0));
    let right = (ix + iw - g, iy + g, g, (ih - g * 2.0).max(0.0));

    [top, bottom, left, right]
}