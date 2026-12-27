# Protocolo 1

ymd ejecuta el programa una vez por texto, lee su salida línea a línea y lo cierra para cancelar.

## Entrada

```
ymd-translate --protocol 1 --text a.jsonl --models carpeta --to es [--from en]
ymd-translate --version
```

| Argumento    | Qué es                                                                                     |
| ------------ | ------------------------------------------------------------------------------------------ |
| `--protocol` | Obligatorio. Con otro número, el programa se niega                                         |
| `--text`     | Las frases: una por línea, `{"id":0,"text":"Hello."}`. Hasta 4 MiB, y 4 KiB por frase      |
| `--models`   | Carpeta con una carpeta por modelo, como `en-es`                                           |
| `--to`       | Idioma al que se traduce, en ISO 639-1                                                     |
| `--from`     | Idioma del texto. Si falta, lo dice el propio texto                                        |

Cada frase se traduce por separado, sin ver las demás. Conviene darlas enteras y con su puntuación.

### Modelos

Cada carpeta lleva `model.bin`, `words.bin`, `source.spm` y, si el idioma de destino tiene vocabulario propio, `target.spm`. `scripts/models.py` las prepara.

**Quien los instala comprueba que son los originales, con su SHA-256.** El programa solo nota los daños que se ven: un archivo que falta, cortado o que no va con los otros. Con uno cambiado por dentro puede traducir mal sin saberlo.

Mientras se usa, un modelo no se cambia en su sitio: se prepara en otra carpeta y se le pone el nombre al final.

Todos traducen desde el inglés o hacia él. Entre otros dos idiomas se pasa por el inglés, con dos modelos.

El programa no escribe archivos ni tiene código de red.

## Salida

Un objeto JSON por línea en `stdout`, en UTF-8.

```
{"type":"ready","protocol":1,"from":"fr","route":["fr-en","en-es"]}
{"type":"sentence","id":0,"text":"Hola a todos."}
{"type":"progress","done":64,"total":900}
{"type":"done"}
{"type":"error","kind":"missing","detail":"…","from":"fr","pairs":["fr-en"]}
```

- **Orden:** `ready`, después `sentence` y `progress`, y al final un solo `done` o `error`. Un `error` puede llegar sin `ready`.
- **Hay éxito solo con `done` y código de salida 0.** Todo lo demás es un fallo, también si el programa se cierra sin decir nada.
- **`sentence`:** llega una por cada línea de la entrada, en el mismo orden y con su `id`. Un texto vacío vuelve vacío.
- **`progress`:** frases hechas y frases en total. Llega cada 64.
- **`stderr`** no forma parte del protocolo.

| `kind`     | Qué falló                                                      | Qué conviene hacer            |
| ---------- | -------------------------------------------------------------- | ----------------------------- |
| `missing`  | Faltan modelos: `pairs` dice cuáles, y `from` desde qué idioma | Instalarlos y repetir         |
| `same`     | El texto ya está en ese idioma, el de `from`                   | No hace falta traducir        |
| `language` | No hay modelo para un idioma, o el texto no deja claro el suyo | Decir el idioma con `--from`  |
| `model`    | Un modelo está dañado                                          | Volver a instalarlo           |
| `text`     | El texto falta, está cortado o tiene una frase demasiado larga | Volver a crearlo              |
| `internal` | Otra cosa, como un argumento desconocido                       | Mostrar `detail`              |

`detail` es texto en inglés para un informe de error. No repite los argumentos ni lleva rutas o texto traducido.

## Cambios

Lo que añada un campo o un tipo de línea conserva el número: quien lee ignora lo que no conoce. Lo que cambie o quite algo lo sube.
