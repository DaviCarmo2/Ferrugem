# Avisos, origem e créditos

## Projeto de fã, não oficial

Este projeto é feito por uma pessoa, Davi Carmo ([DaviCarmo2](https://github.com/DaviCarmo2)), sem fins lucrativos. Quem responde por ele é só essa pessoa. Ele **não** é feito, aprovado, apoiado nem mantido pelas equipes do TerraFirmaGreg, do TerraFirmaCraft, do ArborFirmaCraft, do GregTech CEu, do Create, do Vintage Improvements ou do Horizon. Não peça ajuda a elas por causa dele.

**NOT AN OFFICIAL MINECRAFT PRODUCT. NOT APPROVED BY OR ASSOCIATED WITH MOJANG OR MICROSOFT.**

*This is an unofficial, non-commercial fan project by one person, Davi Carmo, with code written by an AI (Claude). It is not made, approved, endorsed or supported by the TerraFirmaGreg, TerraFirmaCraft, GregTech CEu, Create or Horizon teams.*

## Nomes e marcas

TerraFirmaGreg, TerraFirmaCraft, GregTech, Create, Horizon e Minecraft são nomes dos seus donos. Aparecem aqui só para dizer de onde o projeto parte e em que ele roda. As licenças abaixo não dão direito sobre esses nomes.

## O que não está neste repositório

- Nenhum arquivo do Minecraft: nem código, nem textura, nem som. Para jogar é preciso ter a sua própria cópia do jogo.
- Nenhuma textura, modelo, som ou música do TerraFirmaGreg, do TerraFirmaCraft, do GregTech ou de outro mod. As texturas são desenhadas por `tools/make-textures.mjs`.
- Nenhum arquivo JAR e nenhuma build pronta.

## De onde vem o quê

**O código e o programa que desenha as texturas foram escritos por uma IA,** o Claude, da Anthropic, a pedido e sob a direção de Davi Carmo, a partir de 26/12/2026. Boa parte do código refaz regras lidas no código dos projetos abaixo. Por isso leva a licença deles, e cada um tem o seu crédito.

| Origem | Versão lida | Licença | O que saiu dela | Onde está |
| --- | --- | --- | --- | --- |
| [TerraFirmaCraft](https://github.com/TerraFirmaCraft/TerraFirmaCraft), baseado no trabalho de Robert "Bioxx" Anthony, Amanda "Kittychanley" Halek e outros | 3.2.28, na cópia que vem dentro do TerraFirmaGreg Core | EUPL-1.2 | Calor, metais, ligas, fogueira, forjas, bigorna, cerâmica, lascamento, raspagem, carvoaria, mó, barril e veios | Arquivos `.rs` marcados com `SPDX-License-Identifier: EUPL-1.2`. Também parte dos números e receitas em `mods/frg/data` e `docs/reference` |
| [GregTech CEu Modern](https://github.com/GregTechCEu/GregTech-Modern), da equipe GregTechCEu e colaboradores | 7.5.3 | LGPL-3.0 | Caldeira, turbina, fios, trefila, forno de coque e máquinas a vapor | Arquivos `.rs` marcados com `Origem: GregTech CEu Modern` |
| [TerraFirmaGreg Modern](https://github.com/TerraFirmaGreg-Team/Modpack-Modern) e [Core](https://github.com/TerraFirmaGreg-Team/Core-Modern), da TerraFirmaGreg-Team e colaboradores | 0.13.21 e 0.9.38 | LGPL-3.0 | Receitas, proporções, números, ordem do progresso e a mesa de artesão | `mods/frg/data`, tabelas de `mods/frg/src/sim`, `artisan.rs`, `artisan_table.rs` e `docs/reference` |
| [ArborFirmaCraft](https://github.com/Therighthon/ArborFirmaCraft), de Therighthon e colaboradores | 1.0.24 | EUPL-1.2 | A torneira de seiva e quanto cada árvore pinga | Arquivos `.rs` marcados com `Origem: ArborFirmaCraft` |
| [Create](https://github.com/Creators-of-Create/Create), Copyright (c) The Create Team / The Creators of Create | 6.0.8 | MIT, só o código. A pasta `assets/` dele tem todos os direitos reservados e não foi usada | Eixos, manivela, bacia, suporte, braço mecânico, bomba e bocal | Arquivos `.rs` marcados com `Origem: Create` |
| [Create: Vintage Improvements](https://github.com/SSWTLZZ69/Create-Vintage-Improvements), de Negodya1 e colaboradores | ramo `1.20.1` | MIT, declarada em `gradle.properties` | A câmara de vácuo, usada como prensa | Arquivos `.rs` marcados com `Origem: Create: Vintage Improvements` |
| [Firmalife](https://github.com/eerussianguy/firmalife), Copyright (c) 2022 eerussianguy | 2.1.28 e o ramo `1.20.x` | MIT | A esteira de secagem e a madeira tratada | Arquivos `.rs` marcados com `Origem: Firmalife` e receitas em `mods/frg/data` |
| [horizon-mod-template](https://github.com/horizon-rust/horizon-mod-template), Copyright (c) 2026 Horizon contributors | `19fcbfb` | MIT | Formato dos arquivos de projeto do mod | `mods/frg/Cargo.toml` e `mods/frg/horizon-mod.toml` |

O sorteio que põe os veios no mapa usa dois algoritmos públicos, escritos aqui do zero: Xoroshiro128++, de David Blackman e Sebastiano Vigna, em domínio público, e MD5 (RFC 1321).

O mod usa a API do [Horizon](https://github.com/horizon-rust/horizon) (LGPL-3.0-or-later), que não vem neste repositório.

**O que mudou em relação aos originais:** tudo foi reescrito de Java para Rust, para outro motor, com simplificações. As diferenças estão em `docs/reference`, `docs/DECISIONS.md` e `docs/KNOWN_ISSUES.md`, com as datas no histórico do Git.

## Licenças

- **Projeto em geral:** LGPL-3.0, só a versão 3 (`LGPL-3.0-only`). O texto está em [LICENSE](LICENSE), e o da GPL-3.0, que ela completa, em [LICENSES/GPL-3.0.txt](LICENSES/GPL-3.0.txt).
- **Arquivos marcados com EUPL-1.2:** seguem a [EUPL-1.2](LICENSES/EUPL-1.2.txt), a mesma do TerraFirmaCraft.
- **O que junta as duas partes,** como os dados do mod, as referências e o mod montado, é distribuído sob a LGPL-3.0. O artigo 5 e o apêndice da EUPL permitem isso.
- **O que veio do Create e do Vintage Improvements:** foi publicado por eles sob a [MIT](LICENSES/MIT-create.txt), que pede manter esse aviso. A versão reescrita aqui sai sob a LGPL-3.0, como o resto do projeto.
- **O que veio do Firmalife:** também sob a [MIT](LICENSES/MIT-firmalife.txt), com o mesmo tratamento.
- **Formato do modelo do Horizon:** [MIT](LICENSES/MIT-horizon-mod-template.txt).

Estas regras valem para o histórico inteiro do Git, inclusive os commits antigos em que `Cargo.toml` ainda dizia `LGPL-3.0-or-later`, um valor provisório.

Tudo é entregue **sem garantia de nenhum tipo**, nos termos dessas licenças.

## Achou algum problema?

Se você é autor de um dos projetos citados e quer corrigir um crédito, uma licença ou um nome, ou tirar algo daqui, abra uma [issue](https://github.com/DaviCarmo2/TerraFirmaGreg-Rust-Edition/issues). O pedido terá prioridade.

*If you are an author of one of these projects and want a credit, a license, a name or any content corrected or removed, please open an [issue](https://github.com/DaviCarmo2/TerraFirmaGreg-Rust-Edition/issues). It will be handled first.*
