# The LittleMonty suite

Pick a row and find the smaller positive scalar `d` for which $u([d]G)$ equals the challenge coordinate. Each row defines a Montgomery curve $v^2=u^3+Au^2+u$ over $p=2^b-c$. The curve order is $4r$, the twist order is $2(p+1)-4r$, and the generator uses the even $v$.

The field width $b$, prime offset $c$, coefficient $A$, and generator $u(G)$ are decimal. The subgroup order $r$ and challenge $u(Q)$ are hexadecimal. Challenge coordinates use exactly $\lceil b/8\rceil$ big-endian bytes. [The generation recipe and submission convention are in the README][recipe].

| Curve | $c$ | $A$ | $u(G)$ | Subgroup order $r$ (hex) | Challenge $u(Q)$ (hex) |
| --- | ---: | ---: | ---: | --- | --- |
| LittleMonty10 | 5 | 182 | 5 | `f1` | `03c0` |
| LittleMonty15 | 49 | 238 | 29 | `2033` | `12cc` |
| LittleMonty20 | 5 | 186 | 3 | `3fe0b` | `0a2a5d` |
| LittleMonty25 | 49 | 1502 | 8 | `7ff5bf` | `012b8f50` |
| LittleMonty30 | 41 | 3238 | 2 | `100015b1` | `3e73be0f` |
| LittleMonty35 | 49 | 7746 | 2 | `1ffffb737` | `031dae65ea` |
| LittleMonty40 | 213 | 2210 | 17 | `400003ed61` | `6e409bdd81` |
| LittleMonty45 | 69 | 9870 | 4 | `7ffffe1767b` | `07378c20cb49` |
| LittleMonty50 | 113 | 8066 | 4 | `1000000e405c7` | `00bbc347969832` |
| LittleMonty55 | 169 | 2854 | 8 | `2000000104f8d1` | `6b334e1796ba6d` |
| LittleMonty60 | 93 | 9330 | 4 | `40000001891584d` | `0777e6fc24552298` |
| LittleMonty65 | 49 | 6526 | 15 | `800000006d399401` | `0097c993ce52b04a04` |
| LittleMonty70 | 273 | 24602 | 2 | `ffffffffd74eba7a7` | `3e621d463c9c97700f` |
| LittleMonty75 | 97 | 35750 | 10 | `2000000000088e06bcd` | `005405bda30050a26388` |
| LittleMonty80 | 65 | 44058 | 3 | `40000000000b7549134b` | `f0dc474da0c0c25b9f3c` |
| LittleMonty85 | 61 | 4442 | 16 | `7ffffffffff738c2f3083` | `07930c9e2e0e8d77685754` |
| LittleMonty90 | 33 | 12302 | 4 | `1000000000000f5de1aae87` | `02e45099a40cbd7345dc7455` |
| LittleMonty95 | 37 | 63598 | 13 | `2000000000002e7a4c4e4e11` | `05c9af67f9fc804faef913a8` |
| LittleMonty100 | 153 | 64042 | 4 | `3ffffffffffff9239fcc0fcbd` | `002c4a7f16f81e6f6574f10ac7` |
| LittleMonty105 | 13 | 4150 | 6 | `800000000000061b4ae985fe59` | `0027cf312d0beaefd080a7643eff` |
| LittleMonty110 | 21 | 50654 | 4 | `fffffffffffffcfeed1e79d350b` | `308824bf521350b9e3de11608404` |
| LittleMonty115 | 85 | 5926 | 11 | `200000000000000c712d680b83091` | `035eb03d02777c8cbac19b79ceff0d` |
| LittleMonty120 | 765 | 173922 | 7 | `400000000000000579841251a0bd81` | `1eb5952f14d8f49c1b86fd46b3c022` |
| LittleMonty125 | 9 | 163634 | 25 | `7fffffffffffffff86372349fbba0eb` | `041569559692269f410ce810622e259f` |
| LittleMonty130 | 5 | 18674 | 4 | `ffffffffffffffff3f6840edcd88cf2d` | `00fa6a697428873c047b30316e7f576648` |
| LittleMonty135 | 45 | 81334 | 4 | `2000000000000000018fde1f31ab633159` | `255780794ad194a45b83fa16813bec5a2b` |
| LittleMonty140 | 57 | 63122 | 2 | `3ffffffffffffffffec79dd7028cacf85b3` | `0b01d312411f8d3b6ee0db5df661dc782da5` |
| LittleMonty145 | 453 | 3418 | 4 | `7fffffffffffffffffc32b9f9cd7fc047eb3` | `00d8097b5f9e74e604ec5b591b046fb26757f2` |
| LittleMonty150 | 5 | 37270 | 35 | `ffffffffffffffffffde9c5090f9522c7c023` | `3edbc154e3956836eae08997ac8be83ce15e91` |
| LittleMonty155 | 49 | 243278 | 2 | `20000000000000000000a99ad6004607afe3b59` | `07ae15fea1a3c49b012ca5f665cee7bd5689fd8b` |
| LittleMonty160 | 57 | 17194 | 4 | `4000000000000000000064ae11e6086e9c3625db` | `981dd0da11943cba3faa767c0280b09e34e736ae` |
| LittleMonty165 | 25 | 117654 | 18 | `80000000000000000000194c04786759194dbdf33` | `009b22907600bdc75e918163aa3c2fd16dad389345` |
| LittleMonty170 | 153 | 1018 | 10 | `10000000000000000000005a8d370557c25d25ca3db` | `01fc4f64183cd502a1e2bcc51931d58eac03416d1ac8` |
| LittleMonty175 | 229 | 157650 | 5 | `2000000000000000000000424d6b793456764f6ae329` | `11f1b3c0375c437478cc0270fd95dd801f250dd65b6b` |
| LittleMonty180 | 189 | 88750 | 11 | `3fffffffffffffffffffffe8a30f11409e690514cb697` | `00d55ef4da96c9b5467bb52151fe058c269883b691c6a5` |
| LittleMonty185 | 321 | 17682 | 3 | `800000000000000000000001fdd493ec110030f0febfed` | `014b1ea2d12479c3317084e2bd2e47397e50015660ce6e13` |
| LittleMonty190 | 33 | 62338 | 20 | `100000000000000000000000237598721be820b70a837665` | `1d80a182a538b22698701245578e850c9a50c22cafa5806c` |
| LittleMonty195 | 1005 | 24174 | 9 | `20000000000000000000000006f8c219be83494816eb1d87b` | `06a80950ef8e70153e8553b08dfef3881f11c67a5a36dae1b2` |
| LittleMonty200 | 117 | 392102 | 4 | `40000000000000000000000002afe653cc115640b5a206f537` | `f1f4fb96f543c5210203c03a20be9162d6d82b35c3e1f774ea` |
| LittleMonty205 | 81 | 62390 | 9 | `7ffffffffffffffffffffffffee81ab709af3e59385edfe9497` | `0b9b3ef56f118a23c2643cff1e60102af17af21c33c622aaa3c0` |
| LittleMonty210 | 65 | 35826 | 6 | `1000000000000000000000000004946c00e788a6e3b8b773fbce9` | `007c20eb3c70e67e4f7e15975ea82b1ceba7542854fe514029afff` |
| LittleMonty215 | 157 | 200322 | 5 | `1ffffffffffffffffffffffffffc417755704b18bb5215cae45b09` | `413d25e315c0ad6e6fa502f1c9631022221ff16b290993d3c3ddff` |
| LittleMonty220 | 77 | 38322 | 4 | `4000000000000000000000000001638999058fd883675a5c24c3afb` | `058c17a854ad9f2702fd7e933b275492971fd8acbacacf16ec8c7a6c` |
| LittleMonty225 | 49 | 16678 | 4 | `7fffffffffffffffffffffffffff86bcd1452a01c3558fbc60b06d43` | `00be7d8e33105e2871b8c951ea9d472a628fe92b3dd28e1983b19b615c` |

In the [JSON export][json] and [Sage parameter records][tsv], `u` and `v` give the generator, `target` gives $u(Q)$, and `twist_r` is the twist subgroup order. `abs_D` is the absolute CM discriminant. `k` and `twist_k` are the embedding degrees of the curve and twist. Regenerate this table with `cargo run --quiet --example export -- markdown > SUITE.md`.

[recipe]: README.md#the-littlemonty-suite
[json]: littlemonty.json
[tsv]: littlemonty.tsv
