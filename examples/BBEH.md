# BIG-Bench Extra Hard · Modelshot selection

This is an unofficial selection for paired local testing. Ten problems each cover multistep arithmetic, spatial reasoning and temporal sequences. With equal weight and complete binary answers, one problem changes the overall percentage by 3.33 points. Avoid official leaderboard comparisons and conclusions about general ability. These public prompts may have appeared in training. Keep the upstream canary notices and do not add benchmark examples to training corpora.

## Sources and terms

- [BIG-Bench Extra Hard](https://github.com/google-deepmind/bbeh/tree/80d12ca916b7158f22293fcf3144f4d3d854d4be), Copyright 2025 Google LLC. Kazemi et al., [BIG-Bench Extra Hard](https://arxiv.org/abs/2502.19187), 2025. The spatial problems build on Yamada, Bao, Lampinen, Kasai and Yildirim, [Evaluating spatial understanding of large language models](https://arxiv.org/abs/2310.14540), 2023.
- The [upstream terms](https://github.com/google-deepmind/bbeh/blob/80d12ca916b7158f22293fcf3144f4d3d854d4be/README.md#license-and-disclaimer) identify non-software materials under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Modelshot selects, orders and repackages unchanged inputs and targets, adds source indices and assigns design level 3. Retain the attribution and identify any further changes. No endorsement is implied.
- The Rust final-answer matcher adapts the rules from [evaluate.py](https://github.com/google-deepmind/bbeh/blob/80d12ca916b7158f22293fcf3144f4d3d854d4be/bbeh/evaluate.py), Copyright 2025 Google LLC, licensed under [Apache 2.0](BBEH-APACHE-2.0.txt). It uses Rust strings and numerical parsing. Pathological inputs such as exotic Python numeric literals can differ. The software is provided as is, without warranties. These licenses apply to the respective upstream materials. The Modelshot project license remains pending.

## Reproduce the pack

Check out the revision above separately. Run the following with Python 3.11 or newer from the Modelshot root, substituting the path to the checkout. The builder reads three hash-pinned data files offline. It never imports external software.

```sh
python3 examples/build_bbeh.py /path/to/bbeh rebuilt.modelshot-pack --seed 42
modelshot snapshot --pack rebuilt.modelshot-pack --model mock:perfect --out example.modelshot
```

Within each skill the builder ranks zero-based indices by the SHA-256 of UTF-8 `seed/skill/index` and takes the first ten. The default pack SHA-256 is `79785351aad97985499e45795ae0a524025070c2203e022448f05ef53670c629`. This file digest differs from the embedded typed hash. No answer influenced the selection. Only reference targets are supplied, without proof of a correct solution.
