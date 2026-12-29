# Do minério ao metal: triturar e lavar

Lido do código do TerraFirmaGreg Modern (`61f5a474`) em 28/12/2026, sem jogar o pack. `K:` é `kubejs/server_scripts/tfg/ores_and_materials/`.

O bruto derretido direto é o pior negócio. Uma volta na mó e um banho de água quase triplicam o metal, e os dois já existem na idade do cobre.

| Forma | Rende | De onde sai |
| --- | ---: | --- |
| Pedrinha da superfície | 16 mB | do chão |
| Bruto pobre, normal e rico | 24, 36 e 48 | do bloco |
| Triturado | 80 | mó: um do normal, dois do rico |
| Lavado | 100 | água: o triturado atirado nela, ou posto no barril aberto, que gasta 10 mB por um |
| Punhado de pó | 36 | mó: dois do pobre, um da pedrinha |
| Pó | 144 | quatro punhados na bancada |

Assim, a pedrinha passa de 16 para 36 mB, um minério pobre, de 24 para 72, um normal, de 36 para 100, e um rico, de 48 para 200.

- Na mó: `K:recipes.material_ores.js:25` (pedrinha), `:152-163` (pobre), `:230` (normal) e `:299` (rico).
- Triturado e lavado: `:369-392` e `:430-433`. Punhado e pó: `K:recipes.material_tag_prefixes.js:9-22`.
- **Metal na conta:** esfalerita e os três de ferro têm 90 em cem, cobaltita, 85, e mica, 40. O resultado se arredonda como em `kubejs/startup_scripts/tfc/constants.js:320-324`: um número par fica, e qualquer outro perde um depois de arredondado.
- **Mica dá em dobro:** dois triturados do normal, quatro do rico e um do pobre, porque o GregTech a declara com `ore(2, 1)`. A cassiterita também vinha assim, e o pack a volta para um (`material_modification.ores.js:45`).
- **Calor:** todas têm a capacidade do lingote, 1,429, menos o punhado, com metade (`K:../../gregtech/data.js:36-76`).

## Com eletricidade

- **Triturador.** O de baixa tensão só entrega a primeira saída de cada receita (`GTMachines.java:238-242` e `RecipeHelper.doTrim`, no GregTech CEu Modern). Do normal e do rico ele tira o mesmo que a mó, e do pobre, um triturado em metade das vezes. A vantagem é não girar a mó.
- **Forno elétrico.** O normal, o triturado, o lavado e o pó dão um lingote inteiro, 144 mB, e o rico, dois. É o fim da conta em mB para quem tem energia. Ver [FACTORY.md](FACTORY.md#7-a-oficina).

## O que falta

- **Os triturados a mais** por sorte, de 50, 25 e 12,5 em cem, só vêm na alta tensão.
- **Pó puro**, que sai do lavado triturado de novo.
- **Subprodutos:** o pack solta um pouco de outro metal na lavadora e nos trituradores maiores.
