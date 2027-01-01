# Cómo se firman las versiones de Enye

> English version: [signing.en.md](signing.en.md). Las dos versiones dicen lo mismo.

## Estado actual

- **Atestación de procedencia: sí.** Cada zip publicado lo firma el flujo de publicación de este repositorio con
  [Sigstore](https://www.sigstore.dev/), mediante las atestaciones de artefactos de GitHub. La firma dice qué
  repositorio, qué fichero de flujo y qué tag produjeron el fichero. **No existe ninguna clave privada**: la identidad
  de firma se le concede a esa ejecución del flujo durante unos minutos, así que no hay nada que guardar, rotar ni que
  se pueda filtrar.
- **`SHA256SUMS`: sí.** Permite comprobar la descarga sin tener cuenta.
- **Firma Authenticode (el certificado que mira Windows): no.** Los ejecutables no están firmados con un certificado de
  pago, así que SmartScreen puede avisar la primera vez que se ejecutan. Es lo esperado.

## Comprobar una descarga

Sin cuenta, compara el hash con el fichero `SHA256SUMS` de la versión:

```powershell
$v = '0.1.1'   # la versión que descargaste
(Get-FileHash "Enye-$v-portable-x64.zip" -Algorithm SHA256).Hash.ToLower()
```

Con [GitHub CLI](https://cli.github.com/) y la sesión iniciada, comprueba la firma. Las dos opciones del final
importan: exigen que el zip lo haya construido el flujo de publicación de este repositorio, desde el tag de esa
versión, y no cualquier otro flujo.

```powershell
$v = '0.1.1'   # la versión que descargaste
gh attestation verify "Enye-$v-portable-x64.zip" --repo ZahiriNatZuke/enye `
  --signer-workflow ZahiriNatZuke/enye/.github/workflows/release.yml --source-ref "refs/tags/v$v"
```

Un fichero modificado después de construirse no pasa esta comprobación.

## Cómo se hace una versión

`.github/workflows/release.yml` solo corre con tags `v*` y tiene cuatro trabajos:

| Trabajo | Acceso | Qué hace |
| --- | --- | --- |
| `build` | solo lectura | Rechaza un commit que no esté en `main` o un tag distinto de la versión; pasa las pruebas; compila con las dependencias bloqueadas; empaqueta el zip y entrega su SHA-256 a los siguientes trabajos |
| `attest` | solo la identidad de firma | En una máquina limpia que no clona el repositorio ni ejecuta nada suyo: comprueba el SHA-256 y firma la atestación. Corre en el entorno `release`, que solo acepta tags `v*` |
| `manifest` | solo lectura | Verifica la atestación como lo haría un usuario (repositorio, flujo, tag) y escribe `SHA256SUMS` y las notas |
| `release` | puede escribir versiones | Vuelve a comprobar `SHA256SUMS` y publica |

El trabajo que compila código de terceros nunca tiene la identidad de firma, y el que firma nunca ejecuta código de
terceros. Los tags `v*` no se pueden mover ni borrar.
