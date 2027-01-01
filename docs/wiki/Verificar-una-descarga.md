# Verificar una descarga

> In English: [Verify a download](Verify-a-download)

Cada versión ofrece dos formas de comprobar que el zip que bajaste es el que construyó el proyecto.

## Suma de comprobación (sin cuenta)

Cada versión incluye un fichero llamado `SHA256SUMS`. Calcula el hash de tu descarga y compáralo:

```powershell
(Get-FileHash Enye-0.1.0-portable-x64.zip -Algorithm SHA256).Hash.ToLower()
```

El resultado tiene que ser el mismo texto que la primera columna de `SHA256SUMS`.

## Firma

El zip lleva una atestación de procedencia: una firma que dice qué repositorio, qué flujo y qué tag lo construyeron.
Se hace con [Sigstore](https://www.sigstore.dev/) y no hay ninguna clave privada detrás.

Con [GitHub CLI](https://cli.github.com/) instalado y la sesión iniciada (`gh auth login`):

```powershell
gh attestation verify Enye-0.1.0-portable-x64.zip --repo ZahiriNatZuke/enye
```

Termina con una línea que dice que la verificación fue correcta. Un fichero modificado después de construirse falla.

## Sobre el aviso de SmartScreen

Los programas no están firmados con un certificado Authenticode de pago, que es lo que mira SmartScreen. El aviso no
significa que el fichero esté dañado; significa que Windows no conoce al editor. Verifica la descarga como se explica
arriba y después elige **Más información → Ejecutar de todas formas**.

Más detalle: [docs/signing.es.md](https://github.com/ZahiriNatZuke/enye/blob/main/docs/signing.es.md).
