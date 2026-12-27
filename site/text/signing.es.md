## Política de firma de código (Code signing policy) {#code-signing-policy}

Los archivos aún no están firmados con un certificado de firma de código, así que puede que Windows avise de ellos. Mientras una versión no diga lo contrario, ningún archivo de Tasklumen lleva una firma de código. Esta página cambiará el día en que eso deje de ser así.

Hemos solicitado a [SignPath Foundation](https://signpath.org) la firma de código gratuita para software de código abierto.

Lo que puede mostrar Windows, y lo que te pedimos que no desactives, está en [Antes del primer inicio](/#first-start).

## Comprobar una descarga {#check-a-download}

Puedes comprobar que tienes el archivo que publicamos. Compara su SHA-256 con el que aparece en la [página de inicio](/#check) o en `SHA256SUMS.txt`, junto al archivo en la página de la versión:

```
Get-FileHash .\tasklumen-setup-x64.exe
```

GitHub compila cada programa a partir del código público y guarda un registro de qué archivo salió de qué código. Puedes consultarlo con la línea de comandos de GitHub:

```
gh attestation verify tasklumen-setup-x64.exe --repo solvaris-studio/tasklumen
```

Las dos comprobaciones muestran de dónde viene el archivo. No demuestran que un programa sea inofensivo. [El código fuente es público]({repo}).

## Qué envían los programas {#what-the-programs-send}

Nada sin tu consentimiento. En la página [Privacidad](/privacy/) están los detalles.
