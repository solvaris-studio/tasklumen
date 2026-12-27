## Política de assinatura de código (Code signing policy) {#code-signing-policy}

Os arquivos ainda não estão assinados com um certificado de assinatura de código, então o Windows pode mostrar um aviso sobre eles. Enquanto uma versão não disser o contrário, nenhum arquivo do Tasklumen tem assinatura de código. Esta página muda no dia em que isso deixar de valer.

Enviamos à [SignPath Foundation](https://signpath.org) um pedido de assinatura de código gratuita para software de código aberto.

O que o Windows pode mostrar, e o que pedimos que você não desative, está em [Antes de abrir pela primeira vez](/#first-start).

## Verificar o que você baixou {#check-a-download}

Você pode verificar se tem o arquivo que publicamos. Compare o SHA-256 dele com o que está na [página inicial](/#check) ou em `SHA256SUMS.txt`, ao lado do arquivo na página da versão:

```
Get-FileHash .\tasklumen-setup-x64.exe
```

O GitHub gera cada programa a partir do código-fonte público e guarda um registro de qual arquivo veio de qual código. Com a linha de comando do GitHub, você pode consultá-lo:

```
gh attestation verify tasklumen-setup-x64.exe --repo solvaris-studio/tasklumen
```

As duas formas mostram de onde o arquivo vem. Elas não provam que um programa é inofensivo. [O código-fonte é público]({repo}).

## O que os programas enviam {#what-the-programs-send}

Nada sem o seu sim. Os detalhes estão na página [Privacidade](/privacy/).
