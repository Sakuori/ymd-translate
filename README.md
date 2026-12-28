# ymd-translate

Programa que traduce textos en tu equipo, sin enviar nada a internet. Lo usa [ymd](https://github.com/Sakuori/ymd) para traducir subtítulos.

No está pensado para usarse a mano: recibe frases y las devuelve en otro idioma, en JSON. [PROTOCOL.md](PROTOCOL.md) describe la entrada y la salida.

## Cómo está hecho

- El motor es [fxtranslate](https://crates.io/crates/fxtranslate), de Greg Tatum: el de Firefox, escrito de nuevo en Rust. Se usa su variante sin C++. En Intel y AMD pide SSE4.2, que tienen todos desde 2009.
- Una hora de video se traduce en menos de un minuto, sin gráfica y con unos 150 MB de memoria.
- Sin código de red, y sin `unsafe` propio. La CI traduce en Linux con la red cortada.

## Modelos

Son los de [Firefox](https://github.com/mozilla/translations), de Mozilla, con licencia [MPL 2.0](https://www.mozilla.org/MPL/2.0/) y sin modificar. Cubren 37 idiomas, en los dos sentidos con el inglés; entre los demás se pasa por él.

Van aparte, en la versión [`models-1`](https://github.com/Sakuori/ymd-translate/releases/tag/models-1): un paquete por sentido, de 13 a 48 MB. `models.lock.json` dice de dónde sale cada archivo y su SHA-256.

## Desarrollo

```sh
cargo test                                            # sin modelos
python scripts/models.py get en-es fr-en en-ja        # los deja en ./models
cargo test --release -- --include-ignored             # traduce de verdad
```

Para publicar otros modelos: `python scripts/models.py lock`, revisar el cambio en `models.lock.json` y lanzar el flujo **Models** con un nombre nuevo, como `models-2`.

## Licencia

[MIT](LICENSE). Cada paquete incluye las licencias de las bibliotecas que lleva dentro.
