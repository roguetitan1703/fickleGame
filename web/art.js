// Fickle pixel art. Authored by hand as small grids of palette characters.
// '.' is transparent. '1'..'4' are the dark-to-highlight steps of whatever ramp the tile is drawn
// with (ground, water, a plant's leaf ramp or an animal's coat ramp). '5'..'8' are the steps of a
// second ramp (an animal's markings or shell). Every other character is a fixed palette colour.
// Light comes from the upper left. See docs/ART.md.
(function () {
  const pal = {
    // cold greens          mild greens            warm greens            dry yellows
    a: '#1b3638', b: '#2a5648', c: '#447c5c', d: '#7aae86',
    e: '#1f3d26', f: '#33622d', g: '#55903e', h: '#98c464',
    i: '#35441c', j: '#586f25', k: '#8a9e34', l: '#c5cf66',
    m: '#574420', n: '#8e702d', o: '#c4a047', p: '#e9d688',
    // soil                 sand                   rock                   clay
    q: '#38281f', r: '#583e2d', s: '#77553c', t: '#9b7653',
    u: '#8a724d', v: '#bea26c', w: '#dcc890', x: '#f1e6bc',
    y: '#393c47', z: '#595e6a', A: '#828892', B: '#b2b7bd',
    C: '#552c26', D: '#844230', E: '#b0603d', F: '#d58a5c',
    // shallow water        mid water              deep water
    G: '#2c7a8e', H: '#46a0ad', I: '#78c4c4', J: '#bbe4da',
    K: '#1d5680', L: '#2c75a2', M: '#4697bc',
    N: '#13264c', O: '#1a396b', P: '#245188',
    // snow and ice         ash                    fire
    Q: '#8a9ec0', R: '#bfcee4', S: '#e6eef7', T: '#ffffff',
    U: '#191615', V: '#312e2c', W: '#55504b', X: '#878077',
    Y: '#9f2818', Z: '#de541d', '+': '#f59629', '*': '#ffe078',
    // wood                 flowers and ink
    '%': '#281b16', '&': '#4a3222', '=': '#765336',
    '@': '#d6578a', '#': '#121016',
    // purple, and flesh
    '$': '#35214f', '^': '#5a3a8e', '!': '#8a5bd0', '~': '#bda0ea', '?': '#b8383a',
  };

  const ramps = {
    soil: 'qrst', sand: 'uvwx', rock: 'yzAB', clay: 'CDEF',
    shallow: 'GHIJ', mid: 'KLMI', deep: 'NOPL',
    snow: 'QRST', ash: 'UVWX', fire: 'YZ+*',
    leaf_cold: 'abcd', leaf_mild: 'efgh', leaf_warm: 'ijkl', leaf_dry: 'mnop',
    leaf_dark: 'aefg', leaf_teal: 'bGcd', leaf_olive: 'ijno', leaf_lime: 'fgkl',
    // not a kind's colour: used for any plant standing in frost
    frost: 'bcRS',
    // animal coats: a creature's own colour is snapped to the nearest of these (compare step 3)
    coat_brown: 'qrst', coat_tan: 'uvwx', coat_grey: 'yzAB', coat_rust: 'CDEF', coat_dark: 'UVWX',
    coat_white: 'QRST', coat_green: 'efgh', coat_teal: 'GHIJ', coat_blue: 'NOPL', coat_purple: '$^!~',
    coat_gold: 'mnop', coat_red: 'YZ+*', coat_olive: 'ijkl',
  };

  const tiles = {};
  // T(name, anchorX, anchorY, tint, frame, frame...). Size is read from the first frame.
  function T(name, ax, ay, tint, ...frames) {
    const fr = frames.map((f) => f.trim().split('\n').map((r) => r.trim()).join('\n'));
    const rows = fr[0].split('\n');
    tiles[name] = { w: rows[0].length, h: rows.length, ax, ay, tint, frames: fr };
  }
  // a tile slid sideways and down with wrap-around, for water and rain frames
  function slide(src, dx, dy) {
    const rows = src.trim().split('\n').map((r) => r.trim());
    const h = rows.length, w = rows[0].length, out = [];
    for (let y = 0; y < h; y++) {
      const r = rows[(y - dy + h * 4) % h];
      let s = '';
      for (let x = 0; x < w; x++) s += r[(x - dx + w * 4) % w];
      out.push(s);
    }
    return out.join('\n');
  }

  // ───────────────────────── Ground level: 16 by 16 per cell ─────────────────────────

  T('soil_g0', 8, 15, 'ground', `
    2222222222222222
    2222222223322222
    2212222222222222
    2222222222222122
    2222332222222222
    2222222222222222
    2222222221222222
    3222222222222232
    2222212222222322
    2222222222222222
    2222222233222222
    2122222222222222
    2222222222221222
    2222322222222222
    2223222221222222
    2222222222222222`);

  T('sand_g0', 8, 15, 'ground', `
    3333333333333333
    3334443333333333
    3442223443333333
    3223333224433334
    3333333333224443
    3333333333332222
    3333333333333333
    4443333333334443
    2224433333442224
    3332244334223332
    3333322442333333
    3333333223333333
    3333333333333333
    3344433333333333
    4422244333333334
    2233322443333442`);
  T('sand_g1', 8, 15, 'ground', `
    3333333333333333
    3333333334443333
    3333333442224433
    4433334223333244
    2244442333333322
    3322223333333333
    3333333333333333
    3333344433333333
    3334422244333333
    3442233322443333
    4223333333224444
    2333333333332222
    3333333333333333
    3333333333444333
    3333333444222443
    3333334222333224`);

  T('rock_g1', 8, 15, 'ground', `
    2222222222222222
    2233322222222222
    2322221222333322
    2322221223222212
    2222221123222212
    2111112223222212
    2222222222222112
    2222333222111122
    2223222122222222
    2223222122223322
    2222222122232221
    3222111222232221
    2212222222222221
    2222223332221112
    2222232221222222
    2222222221222222`);
  T('rock_g0', 8, 15, 'ground', `
    2222222222222222
    2222222322222222
    2222222222221222
    2212222222212222
    2221222222122222
    2222122222222222
    2222222222222322
    2223222222222222
    2222222221222222
    2222222212222222
    2222222122222232
    2322221222222222
    2222222222222222
    2222222222322122
    2222122222222212
    2222222222222222`);

  T('clay_g0', 8, 15, 'ground', `
    3333313333333333
    3433313333334333
    3333331333333311
    3333331333331133
    1133333133313333
    3311333311133333
    3333113313333433
    3343331133333333
    3333331333333333
    3333313333333331
    3333313333433113
    1113133333331333
    3331333333313333
    3331333311133333
    3433133113333343
    3333311333333333`);

  // Water. Drawn with the shallow, mid or deep ramp. Four frames drift the wave marks.
  const WATER = `
    2222222222222222
    2222222222233222
    2233322222222222
    2222222222222222
    2222222222222222
    2222222334222222
    2222222222222222
    1122222222222222
    2222222222222233
    2222222222222222
    2222333222222222
    2222222222211222
    2222222222222222
    2222222222433222
    2222222222222222
    2223322222222222`;
  T('water_g0', 8, 15, 'water', WATER, slide(WATER, 1, 0), slide(WATER, 2, 0), slide(WATER, 1, 1));

  // shore: a strip of foam, drawn along a water cell's edge that touches land (rotate for sides)
  T('foam_g0', 8, 15, null, `
    .JJ..JJJJ...JJ.J
    J..JJ...JJJJ..J.
    ......J.......I.
    ..I........I....`,
  `
    J.JJJ..JJ.JJJ...
    .J...JJ..J...JJJ
    ...I.......J....
    .........I......`);

  T('ice_g0', 8, 15, null, `
    SSSSSSSSSSSSSSSS
    STTTSSSSSSRSSSSS
    STSSSSSSSRSSSTTS
    SSSSSSSSRRSSSSTS
    SSSSRSSRSSSSSSSS
    SSSSSRRSSSSSSSSS
    SSSSSRSSSSSSSRRS
    STTSSRSSSSSRRSSS
    STSSSSRSSSRSSSSS
    SSSSSSSRRRSSSSSS
    SSSSSSSSSRSSSSSS
    RRSSSSSSSSRSSTSS
    SSRRSSSSSSSRSSSS
    SSSSRSSTTSSSRSSS
    SSSSSRSTSSSSSRRS
    SSSSSSRSSSSSSSSR`);
  T('snow_g0', 8, 15, null, `
    SSSSSSSSSSSSSSSS
    SSSTTSSSSSSSSSSS
    SSTTSSSSSSSRRSSS
    SSSSSSSSSSRSSSSS
    SSSSSSSSSSSSSSSS
    SSSSSSRSSSSSSTSS
    SRRSSSSSSSSSTTSS
    SSSSSSSSSSSSSSSS
    SSSSSSSSSRRSSSSS
    SSSTSSSSSSSSSSSS
    SSTTSSSSSSSSSSRS
    SSSSSSSSSSSSSSSS
    SSSSSSRRSSSSSSSS
    SSSSSSSSSSSTSSSS
    RSSSSSSSSSTTSSSS
    SSSSSSSSSSSSSSSS`);

  // ── plants at ground level. Anchor is where the stem meets the ground. ──





  T('grass_g0', 3, 5, 'leaf', `
    .3...4.
    .3.3.3.
    3.23.2.
    2.2323.
    .22222.
    ..121..`);
  T('grass_g1', 3, 5, 'leaf', `
    ...4...
    4..3..3
    3.3.3.2
    .23232.
    .22122.
    ..121..`);
  T('grass_g2', 2, 3, 'leaf', `
    .3.4.
    3.3.2
    .232.
    .121.`);


  T('moss_g0', 5, 3, 'leaf', `
    ..3343....
    .343323332
    3332322221
    .22212111.`);
  T('moss_g1', 3, 2, 'leaf', `
    .3343.
    343221
    .2211.`);


  T('waterweed_g0', 4, 4, 'leaf', `
    ..3343...
    .3443322@
    3433.221@
    .3322211.
    ..22111..`);
  T('waterweed_g1', 3, 3, 'leaf', `
    .3343..
    344.221
    3322211
    .22111.`);

  // shadow cast to the lower right of a tall plant: the darkest step of the ground it falls on,
  // dithered. Draw it first, anchored at the stem
  T('shadow_g0', 3, 2, 'ground', `
    ..1.1.1.1...
    .1.1.1.1.1.1
    1.1.1.1.1.1.
    .1.1.1.1.1..
    ..1.1.1.....`);
  T('shadow_g1', 2, 1, 'ground', `
    .1.1.1.
    1.1.1.1
    .1.1.1.`);

  // ── fire and after ──
  T('fire_g0', 4, 11, null, `
    ....+....
    ...Z+....
    ...+*Z...
    ..Z+*+...
    ..+**+Z..
    .Z+***+..
    .+****++.
    Z+*****++
    Z++***++Z
    YZ++*++ZY
    .YZZ+ZZY.
    ..YYYYY..`,
  `
    .....+...
    ....+Z...
    ...Z*+...
    ...+**+..
    ..Z+**+..
    ..+***+Z.
    .Z+***++.
    .+*****++
    Z++****++
    YZ++*+++Y
    .YZZ++ZY.
    ..YYYYY..`,
  `
    ...+.....
    ...+Z....
    ..Z*+....
    ..+**+.+.
    ..+**++Z.
    .Z+***+..
    .++****++
    Z+*****++
    Z+****+++
    YZ++*++ZY
    .YZ+ZZZY.
    ..YYYYY..`,
  `
    .........
    ....+..+.
    ...Z*+...
    ..Z+**+..
    ..+***+Z.
    .Z+***++.
    .+*****++
    Z+*****ZZ
    Z++***++Z
    YZ++*++ZY
    .YZZ+ZZY.
    ..YYYYY..`);

  T('ember_g0', 8, 15, null, `
    ................
    ....Z...........
    ...........Y....
    ................
    .......+........
    ..Y.............
    .............Z..
    ................
    ......Y...+.....
    ................
    ..+.............
    ............Y...
    .....Z..........
    ................
    ..........Z...+.
    .Y..............`,
  `
    ................
    ....Y...........
    ...........Z....
    ................
    .......Z........
    ..+.............
    .............Y..
    ................
    ......Z...Y.....
    ................
    ..Y.............
    ............+...
    .....Y..........
    ................
    ..........Y...Z.
    .Z..............`);

  T('scorch_g0', 8, 15, null, `
    ..VV....VVV.....
    .VUUV..VUUVV..V.
    VUUUVVVUUUUV.VUV
    VUUWUUUUUVUUVUUV
    .VUUUUVUUUUUUUV.
    ..VUUUUUUWUUUV..
    .VUUVUUUUUUUUUV.
    VUUUUUUUVUUUWUUV
    VUWUUUUUUUUUUUUV
    .VUUUUVUUUUVUUV.
    ..VUUUUUUUUUUV..
    .VUUUWUUUVUUUUV.
    VUUUUUUUUUUUUUUV
    VUVUUUVVUUUWUUV.
    .V.VUUV.VUUUVV..
    ....VV...VVV....`);


  T('rain_g0', 8, 15, null, `
    ....R...........
    ...R........R...
    ...........R....
    ................
    ........R.......
    .R.....R........
    R...............
    ..............R.
    .............R..
    .....R..........
    ....R...........
    ................
    ...........R....
    ..R.......R.....
    .R..............
    ................`);
  tiles.rain_g0.frames.push(slide(tiles.rain_g0.frames[0], -2, 4), slide(tiles.rain_g0.frames[0], -4, 8), slide(tiles.rain_g0.frames[0], -6, 12));

  // ───────────────────────── Country level: 8 by 8 per cell ─────────────────────────

  T('soil_c0', 4, 7, 'ground', `
    22222222
    22322212
    22222222
    21222232
    22222222
    22223222
    22122222
    22222222`);
  T('sand_c0', 4, 7, 'ground', `
    33333333
    34433333
    42244334
    33322442
    33333223
    33443333
    44224433
    22332244`);
  T('rock_c0', 4, 7, 'ground', `
    22222222
    23322212
    22212122
    22221222
    12222232
    21222222
    22223212
    22222122`);
  T('clay_c0', 4, 7, 'ground', `
    33313333
    33331333
    11331331
    33113113
    33331333
    33313333
    11313331
    33133313`);
  const WATERC = `
    22222222
    22223322
    22222222
    33222222
    22222222
    22222342
    22112222
    22222222`;
  T('water_c0', 4, 7, 'water', WATERC, slide(WATERC, 1, 0), slide(WATERC, 2, 0), slide(WATERC, 1, 1));
  T('foam_c0', 4, 7, null, `
    J.JJJ.J.
    .J...J.J`, `
    .JJ.JJ.J
    J..J..J.`);
  T('ice_c0', 4, 7, null, `
    SSSSSSSS
    STSSSRSS
    SSSSRSSS
    SSRRSSSS
    SSRSSSTS
    SSSRSSSS
    RSSSRSSS
    SRSSSSSS`);
  T('snow_c0', 4, 7, null, `
    SSSSSSSS
    STTSSSSS
    SSSSSRSS
    SSSSSSSS
    SSSSSSTS
    SRSSSSSS
    SSSSTSSS
    SSSSSSSS`);

  T('cane_c0', 1, 6, 'leaf', `
    .3.
    343
    .2.
    .3.
    .2.
    .2.
    .1.`);
  T('shrub_c0', 2, 3, 'leaf', `
    .343.
    34321
    32211
    .211.`);
  T('grass_c0', 1, 2, 'leaf', `
    3.4
    232
    .1.`);
  T('herb_c0', 1, 3, 'leaf', `
    .@.
    .3.
    323
    .1.`);
  T('herb_c1', 1, 3, 'leaf', `
    .T.
    .3.
    323
    .1.`);
  T('moss_c0', 2, 1, 'leaf', `
    .343.
    32211`);
  T('reed_c0', 1, 5, 'leaf', `
    =.=
    &.&
    3.2
    2.3
    2.2
    1.1`);
  T('waterweed_c0', 2, 2, 'leaf', `
    .343.
    34221
    .211.`);
  T('fire_c0', 2, 5, null, `
    ..+..
    .Z+..
    .+*+.
    Z+**+
    Z+*+Z
    .YZY.`, `
    ..+..
    ..+Z.
    .+*+.
    +**+Z
    Z+*+Z
    .YZY.`);
  T('scorch_c0', 4, 7, null, `
    .VV..VV.
    VUUVVUUV
    VUUUUWUV
    .VUUUUV.
    VUWUUUUV
    VUUUVUUV
    VUVUUVV.
    .V.VV...`);
  T('stump_c0', 1, 2, null, `
    &=&
    .%.
    UVU`);
  T('rain_c0', 4, 7, null, `
    ...R....
    ..R.....
    ......R.
    .....R..
    R.......
    ........
    ...R....
    ..R.....`);
  tiles.rain_c0.frames.push(slide(tiles.rain_c0.frames[0], -2, 4));

  // ───────────────────────── Map level: 4 by 4 per cell ─────────────────────────

  T('soil_m0', 2, 3, 'ground', `
    2222
    2322
    2221
    2222`);
  T('sand_m0', 2, 3, 'ground', `
    3343
    4233
    3334
    3342`);
  T('rock_m0', 2, 3, 'ground', `
    2322
    2212
    2122
    2223`);
  T('clay_m0', 2, 3, 'ground', `
    3313
    3133
    1331
    3313`);
  T('water_m0', 2, 3, 'water', `
    2222
    2332
    2222
    3222`, `
    2222
    2233
    2222
    2322`);
  T('ice_m0', 2, 3, null, `
    SSSS
    STSR
    SSRS
    RSSS`);
  T('snow_m0', 2, 3, null, `
    SSSS
    STSS
    SSSR
    SSSS`);
  T('broadleaf_m0', 2, 3, 'leaf', `
    .34.
    3432
    2321
    .11.`);
  T('broadleaf_m1', 2, 3, 'leaf', `
    34.3
    3232
    2121
    .1.1`);
  T('conifer_m0', 2, 3, 'leaf', `
    .4..
    .32.
    3321
    .11.`);
  T('conifer_m1', 2, 3, 'leaf', `
    ..4.
    4.32
    3221
    21.1`);
  T('cane_m0', 2, 3, 'leaf', `
    3.4.
    2.3.
    2.2.
    1.1.`);
  T('shrub_m0', 2, 3, 'leaf', `
    ....
    .34.
    3221
    .11.`);
  T('grass_m0', 2, 3, 'leaf', `
    ....
    .3.4
    ....
    3.2.`);
  T('grass_m1', 2, 3, 'leaf', `
    4...
    ..3.
    .2..
    ...3`);
  T('herb_m0', 2, 3, 'leaf', `
    ..@.
    .3..
    ...3
    2...`);
  T('moss_m0', 2, 3, 'leaf', `
    ....
    .32.
    ....
    2..3`);
  T('reed_m0', 2, 3, 'leaf', `
    =...
    3.=.
    2.3.
    ..2.`);
  T('waterweed_m0', 2, 3, 'leaf', `
    ....
    .34.
    .22.
    ....`);
  T('fire_m0', 2, 3, null, `
    .+..
    .*+.
    Z*+Z
    YZZY`, `
    ..+.
    .+*.
    Z+*Z
    YZZY`);
  T('scorch_m0', 2, 3, null, `
    .VU.
    VUUV
    UUWU
    .UV.`);

  // ───────────────────────── Interface icons: 16 by 16 ─────────────────────────
  // Drawn in ink '#' with one or two palette colours. Shown on a sand-coloured button.

  T('icon_lock', 8, 15, null, `
    ................
    .....######.....
    ....#BBBBBB#....
    ...#BB####AB#...
    ...#B#....#A#...
    ...#B#....#A#...
    ..############..
    ..#ppppppppoo#..
    ..#pooo##ooon#..
    ..#poo####oon#..
    ..#poo####oon#..
    ..#pooo##ooon#..
    ..#pooo##ooon#..
    ..#onnnnnnnnn#..
    ..############..
    ................`);
  T('icon_unlock', 8, 15, null, `
    ................
    .######.........
    #BBBBBB#........
    #B####AB#.......
    #B#...#A#.......
    #B#...#A#.......
    ###.############
    ....#ppppppppoo#
    ....#pooo##ooon#
    ....#poo####oon#
    ....#poo####oon#
    ....#pooo##ooon#
    ....#pooo##ooon#
    ....#onnnnnnnnn#
    ....############
    ................`);
  T('icon_dice', 8, 15, null, `
    ................
    ......####......
    ....##TTTT##....
    ..##TTT##TTT##..
    .#TTTTT##TTTTT#.
    .#S##TTTTTT##R#.
    .#SSS##TT##RRR#.
    .#S#SSS##RRR#R#.
    .#S#SSS#RRRRRR#.
    .#SSSSS#RR#RRR#.
    .#SSS#S#RRRRRR#.
    .#SSS#S#R#RRRR#.
    ..##SSS#RRRR##..
    ....##S#RR##....
    ......####......
    ................`);
  T('icon_raise', 8, 15, null, `
    ................
    .......##.......
    ......#TT#......
    .....#TTTT#.....
    ....###TT###....
    ......#TT#......
    ......####......
    ................
    ......##........
    .....#AA#..##...
    ....#ABAA##zA#..
    ...#ABAAzAzAAz#.
    ..#ABAAAzzAAAzz#
    .#AAAAAzzAAAAzzz
    ################
    ................`);
  T('icon_lower', 8, 15, null, `
    ................
    ......####......
    ......#TT#......
    ....###TT###....
    .....#TTTT#.....
    ......#TT#......
    .......##.......
    ................
    ................
    ###..........###
    #ss##......##rr#
    #ssss##..##rrrr#
    #sssssr##rrrrrr#
    #ssssrrrrrrrrrr#
    ################
    ................`);
  T('icon_water', 8, 15, null, `
    ................
    .......#........
    ......#H#.......
    ......#H#.......
    .....#HIH#......
    .....#HIH#......
    ....#HIJHH#.....
    ...#HIJHHHH#....
    ...#HIJHHHG#....
    ..#HIJHHHHGG#...
    ..#HIHHHHHGG#...
    ..#HHHHHHGGG#...
    ...#HHHHGGG#....
    ....#GGGGG#.....
    .....#####......
    ................`);
  T('icon_drain', 8, 15, null, `
    ................
    ..#..........#..
    ..#HHHHHHHHHH#..
    ..#HIIHHHHHHG#..
    ..#HHHHHHHHGG#..
    ...#HHHHHHGG#...
    ....#HHHHGG#....
    .....##HG##.....
    .......##.......
    .......#H#......
    ................
    .......#H#......
    ................
    ......#G#.......
    ................
    ................`);
  T('icon_heat', 8, 15, null, `
    ................
    .......+........
    ..+....+....+...
    ...+.......+....
    ......###.......
    .....#***#......
    ....#****+#.....
    ++..#***++#..++.
    ....#**+++#.....
    .....#+++#......
    ......###.......
    ...+.......+....
    ..+....+....+...
    .......+........
    ................
    ................`);
  T('icon_cold', 8, 15, null, `
    ................
    .......L........
    .....L.L.L......
    ......LLL.......
    ..L....L....L...
    .L.L...L...L.L..
    ..LLL..L..LLL...
    .....LLTLL......
    ..LLL..L..LLL...
    .L.L...L...L.L..
    ..L....L....L...
    ......LLL.......
    .....L.L.L......
    .......L........
    ................
    ................`);
  T('icon_seed', 8, 15, null, `
    ................
    ..........##....
    ........##hh#...
    .......#hhhg#...
    .......#hhgg#...
    ...##...#gg#....
    ..#hh#...#f#....
    ..#hgg#..#f#....
    ...#gg#.#f#.....
    ....##f#f#......
    ......#f#.......
    ......#f#.......
    ....###f###.....
    ...#sstttss#....
    ..############..
    ................`);
  T('icon_clear', 8, 15, null, `
    ................
    ...........##...
    ..........#==#..
    .........#==&#..
    ........#==&#...
    .......#==&#....
    ......#==&#.....
    .....#xx&#......
    ....#xwxx#......
    ...#xwwxw#......
    ..#xwxwwv#......
    ..#wxwwvv#......
    ..#wwwvv#.......
    ...#vvv#........
    ....###.........
    ................`);
  T('icon_feed', 8, 15, null, `
    ................
    ................
    ....@.....*.....
    ...........!....
    ..*...@.........
    .........*...@..
    ....!...........
    ..@.....@..*....
    ................
    ................
    ..############..
    .#sstsstsstsss#.
    .#srssrssrssrs#.
    .#rrrrrrrrrrrr#.
    ..############..
    ................`);
  T('icon_lightning', 8, 15, null, `
    ................
    .........###....
    ........#**#....
    .......#**#.....
    ......#**#......
    .....#**#.......
    ....#***####....
    ....####***#....
    .......#**#.....
    ......#**#......
    .....#**#.......
    ....#**#........
    ....#*#.........
    ....##..........
    ................
    ................`);
  T('icon_ground', 8, 15, null, `
    ................
    ................
    ..############..
    ..#wwwxwwwwwx#..
    ..#wxwwwwxwww#..
    ..############..
    ..#ssstssssts#..
    ..#stsssstsss#..
    ..############..
    ..#EEEFEEEEFE#..
    ..#EFEEEEFEEE#..
    ..############..
    ..#AAzAABAzAA#..
    ..#AzAAzAAAzA#..
    ..############..
    ................`);
  T('icon_look', 8, 15, null, `
    ................
    ....#####.......
    ...#JJJJJ#......
    ..#JTTJJJJ#.....
    .#JTTJJJJJI#....
    .#JTJJJJJII#....
    .#JJJJJJJII#....
    .#JJJJJJIII#....
    .#JJJJJIIII#....
    ..#JJIIIII#.....
    ...#IIIII###....
    ....#####&==#...
    .........#&==#..
    ..........#&==#.
    ...........###..
    ................`);
  T('icon_fork', 8, 15, null, `
    ................
    ..####....####..
    ..#gg#....#++#..
    ..#gg#....#++#..
    ..####....####..
    ...##......##...
    ...##......##...
    ...###....###...
    ....###..###....
    .....######.....
    ......####......
    .......##.......
    .......##.......
    ......####......
    ......#HH#......
    ......####......`);
  T('icon_pause', 8, 15, null, `
    ................
    ................
    ...####..####...
    ...#xx#..#xx#...
    ...#xx#..#xx#...
    ...#xx#..#xx#...
    ...#xx#..#xx#...
    ...#xx#..#xx#...
    ...#xx#..#xx#...
    ...#xx#..#xx#...
    ...#xx#..#xx#...
    ...#xx#..#xx#...
    ...####..####...
    ................
    ................
    ................`);
  T('icon_play', 8, 15, null, `
    ................
    ................
    ....##..........
    ....#x##........
    ....#xxx##......
    ....#xxxxx##....
    ....#xxxxxxx##..
    ....#xxxxxxxxx#.
    ....#xxxxxxx##..
    ....#xxxxx##....
    ....#xxx##......
    ....#x##........
    ....##..........
    ................
    ................
    ................`);

  // ───────────────────────── Second pass: outlined sprites ─────────────────────────
  // O() draws a one-pixel edge round a sprite so it stands off the ground.
  //   'full'  dark edge all round (animals, objects)
  //   'sel'   dark edge on the lower right, the ramp's dark step on the lit upper left (plants)
  //   'drop'  dark edge on the lower right only (small soft things)
  function edge(src, mode, lit) {
    const rows = src.trim().split('\n').map((r) => '.' + r.trim() + '.');
    const w = rows[0].length;
    rows.unshift('.'.repeat(w)); rows.push('.'.repeat(w));
    const h = rows.length, on = (x, y) => y >= 0 && y < h && x >= 0 && x < w && rows[y][x] !== '.';
    const out = [];
    for (let y = 0; y < h; y++) {
      let s = '';
      for (let x = 0; x < w; x++) {
        if (rows[y][x] !== '.') { s += rows[y][x]; continue; }
        // a one-pixel gap between two legs or stems stays open
        if (on(x - 1, y) && on(x + 1, y) && !on(x, y - 1)) { s += '.'; continue; }
        const shade = on(x - 1, y) || on(x, y - 1);   // we are to the right of or below the sprite
        const light = on(x + 1, y) || on(x, y + 1);
        if (shade) s += '%';
        else if (light && mode === 'full') s += '%';
        else if (light && mode === 'sel') s += lit;
        else s += '.';
      }
      out.push(s);
    }
    return out.join('\n');
  }
  function O(name, ax, ay, tint, mode, ...frames) {
    T(name, ax + 1, ay + 1, tint, ...frames.map((f) => edge(f, mode, '1')));
  }
  // swap the last rows of a frame: used for walking legs
  function legs(src, tail) {
    const a = src.trim().split('\n').map((r) => r.trim()), b = tail.trim().split('\n').map((r) => r.trim());
    return a.slice(0, a.length - b.length).concat(b).join('\n');
  }

  // ── ground ──
  T('soil_g1', 8, 15, 'ground', `
    2222122222222222
    2223322222221222
    2233222222212222
    2222222122222232
    2112222222223322
    2222222222222222
    2222233222122222
    2222332222222221
    1222222222222211
    2222222221222222
    2322222213222222
    2332212222222332
    2222122222223322
    2222222222222222
    2212222332222122
    2222222322221222`);
  T('soil_g2', 8, 15, 'ground', `
    2222222222222222
    2122222222332222
    2212222223322222
    2222222222222122
    2222332222221222
    2223322222222222
    2222222212222222
    3222222122222223
    3322222222222233
    2222222222222222
    2222122222332222
    2221222223322212
    2222222222222122
    2332222222222222
    2322222122222222
    2222221222222222`);
  // loose things lying on the ground
  T('pebble_g0', 2, 2, null, `
    .AB..
    zAAz.
    .yz..`);
  T('pebble_g1', 1, 1, null, `
    AB.
    zy.`);
  T('litter_g0', 4, 3, 'leaf', `
    ..2....3
    1....2..
    ...3....
    .2....1.`);

  // ── trees ──
  O('broadleaf_g0', 9, 22, 'leaf', 'sel', `
    ......333333......
    ....3344433333....
    ...344443333332...
    ..34443333443322..
    .3443333344433222.
    .3433323344333222.
    343332233433322221
    333322334333222221
    332223333332222211
    322334433222332211
    323344433223443211
    233444332234433211
    233443322233332111
    .23333222223322111
    .1222222122222111.
    ..11222112211111..
    ....1111&&1111....
    ........=&........
    ........=&........
    ........=&........
    ........=&........
    .......==&&.......
    ......=&.&.&......`);
  O('broadleaf_g1', 10, 19, 'leaf', 'sel', `
    ....3333........3333..
    ..33444333....33444332
    .3444433332..334443322
    .3443333322.3344333222
    34433332223334433322221
    3433322233443332222211.
    3332223344433322332211.
    3322334443332223443211.
    2333344333222234432111.
    .233433222222233321111.
    .12333222122222221111..
    ..112222221211111111...
    ....1111&&11111........
    ........=&&=...........
    .....=..=&=............
    ......===&.............
    ........=&.............
    ........=&.............
    .......==&&............
    ......=&.&.&...........`);
  O('broadleaf_g2', 6, 23, 'leaf', 'sel', `
    .....3333.....
    ...33444333...
    ..3444433332..
    .344433333322.
    .343333443222.
    34333334443221
    33322234433221
    33223333332211
    32334432222211
    33444332233111
    .344332234421.
    .233322344321.
    33322223433111
    34432223332111
    3443322222111.
    .33332221111..
    .2332221111...
    ..22211&1.....
    .....=&.......
    .....=&.......
    .....=&.......
    .....=&.......
    ....==&&......
    ...=&.&.&.....`);
  O('conifer_g0', 6, 23, 'leaf', 'sel', `
    ......4.....
    .....34.....
    .....32.....
    ....3321....
    ....4321....
    ...343221...
    ...332211...
    ..34322211..
    ....3221....
    ...343221...
    ..34332211..
    .3433222111.
    ...332211...
    ..34332211..
    .3433222111.
    343322221111
    ..33222111..
    .3432222111.
    343322221111
    .112221111..
    .....=&.....
    .....=&.....
    .....=&.....
    ....==&&....`);
  O('conifer_g1', 4, 17, 'leaf', 'sel', `
    ....4....
    ....32...
    ...3321..
    ...4321..
    ..343221.
    ...3221..
    ..34221..
    .3432211.
    ..332211.
    .34322211
    343322211
    ..332211.
    .34322211
    343222111
    .1122111.
    ....=&...
    ....=&...
    ...==&&..`);
  O('conifer_g2', 5, 19, 'leaf', 'sel', `
    .....4.....
    ....34.....
    ....321....
    ...3421....
    ..343221...
    .34332211..
    ...3221....
    ..343221...
    .3433221...
    34332221...
    ..3322211..
    .343222111.
    3433222111.
    ..33221111.
    .3432221111
    34332221111
    .112221111.
    .....=&....
    .....=&....
    ....==&&...`);
  // leafless: a tree in deep frost, or one that has died standing
  O('bare_g0', 6, 17, null, 'drop', `
    ..=...=....=.
    ..&=..&...=&.
    ...&.=&..=&..
    .=..&&..=&...
    .&=..&.=&....
    ..&&.&=&..=..
    ....&&&..=&..
    .....&&=&&...
    .....=&&.....
    .....=&......
    .....=&......
    .....=&......
    .....=&......
    .....=&......
    .....=&......
    ....==&......
    ....=&&&.....
    ...=&.&.&....`);
  // burnt standing trunk and a cut or burnt stump
  O('snag_g0', 2, 10, null, 'drop', `
    .V...
    .UV.V
    .UVV.
    .UV..
    VUV..
    .UV..
    .UV..
    .UW..
    .UV..
    VUVV.
    UVUVU`);
  O('stump_g0', 2, 4, null, 'drop', `
    .=&=.
    =&%&=
    .&%&.
    =&%&&
    &.&.&`);

  // ── smaller plants ──
  O('shrub_g0', 5, 7, 'leaf', 'sel', `
    ...343.....
    ..3443322..
    .344332322.
    3433323221.
    3332322221.
    .232222111.
    ..2121111..
    ....&.&....`);
  O('shrub_g1', 5, 8, 'leaf', 'sel', `
    ....33.....
    ..334432...
    .344@3332..
    3433332@2..
    333@322221.
    3323222@11.
    .222@2111..
    ..211111...
    ....&.&....`);
  O('shrub_g2', 6, 6, 'leaf', 'sel', `
    ..34...33....
    .3443.3432...
    344332343221.
    3332223322211
    .22221222111.
    ..211.2111...
    ...&....&....`);
  T('herb_g0', 2, 4, 'leaf', `
    .@*@.
    ..@..
    3.2.3
    .232.
    ..1..`);
  T('herb_g1', 2, 4, 'leaf', `
    .T.T.
    ..*..
    .T2T.
    3.2.3
    .212.`);
  T('herb_g2', 2, 3, 'leaf', `
    3.4.3
    .323.
    2.2.2
    .212.`);
  T('herb_g3', 2, 4, 'leaf', `
    ..!..
    .!*!.
    ..2.3
    .32..
    ..1..`);
  O('cane_g0', 4, 17, 'leaf', 'drop', `
    ..3.....
    .343..3.
    .32.334.
    3421.32.
    .32..321
    .2.3.2..
    .3.243..
    .2.32.2.
    .1.2..3.
    .3.1..2.
    .2.3..1.
    .2.2..3.
    .1.2..2.
    .2.1..2.
    .2.3..1.
    .1.2..2.
    .2.1..2.
    .1.1..1.`);
  O('cane_g1', 3, 14, 'leaf', 'drop', `
    ...3..
    .3343.
    342.3.
    .2..32
    .3.34.
    .2.32.
    .1..2.
    .3..1.
    .2..3.
    .2..2.
    .1..2.
    .3..1.
    .2..3.
    .1..2.
    .1..1.`);
  O('reed_g0', 3, 12, 'leaf', 'drop', `
    .=....
    .&..=.
    .&..&.
    .3..&.
    .2.33.
    32.2.3
    .2.2.2
    .3.3.2
    .2.2.3
    .2.2.2
    .1.2.1
    .2.1.2
    .1.1.1`);
  O('reed_g1', 2, 9, 'leaf', 'drop', `
    ..=.
    ..&.
    .3&.
    3.3.
    2.2.
    .32.
    .2.3
    .2.2
    .1.2
    .1.1`);
  // fruit: stamped onto a canopy or shrub when the plant is spending on seed
  T('fruit_g0', 3, 2, null, `
    .Z....+
    ...+...
    Z.....Z
    ...Z...`);
  T('fruit_g1', 3, 2, null, `
    .!....~
    ...!...
    ~.....!
    ...~...`);
  // eaten down: what a grazed cell shows instead of full grass
  T('grazed_g0', 3, 1, 'leaf', `
    2.1.2.1
    1.1.1.1`);

  // ───────────────────────── Animals ─────────────────────────
  // Drawn facing right; mirror for left. Frames 0 and 1 walk; frame 2, where present, is the
  // animal feeding or resting. '1'..'4' is the coat, '5'..'8' the markings (belly, shell, stripe).
  // Each animal tile also carries head: [x, y], where horns, tusks and crests are pinned.

  const WALKER = `
    .........3.3.
    .........333.
    .........3#32
    .3333333332..
    4433333333...
    3333353332...
    2777777772...
    .2.2...2.2...
    .2.2...2.2...
    .1.1...1.1...
    .1.1...1.1...`;
  O('walker_g0', 6, 10, 'coat', 'full', WALKER, legs(WALKER, `
    ..22...22....
    ..2.2..2.2...
    .1..1.1..1...
    .1...1....1..`), `
    .............
    .............
    .............
    .3333333333..
    44333333333..
    333335333233.
    2777777772333
    .2.2...2.23#3
    .2.2...2.2.32
    .1.1...1.1...
    .1.1...1.1...`);
  tiles.walker_g0.head = [11, 1];

  const FAWN = `
    ......3.3
    ......3#3
    .3333332.
    3353332..
    2777772..
    .2.2.2.2.
    .1.1.1.1.`;
  O('walker_g1', 4, 6, 'coat', 'full', FAWN, legs(FAWN, `
    ..2..2.2.
    .1..1...1`));
  tiles.walker_g1.head = [8, 1];

  const STOUT = `
    ...333333333....
    .33443333333.3..
    3443333333333333
    33335333333333#3
    3333333333223333
    2333333332222233
    2277777772222...
    .22.22..22.22...
    .22.22..22.22...
    .11.11..11.11...`;
  O('stout_g0', 7, 9, 'coat', 'full', STOUT, legs(STOUT, `
    .22.22..22.22...
    22...22.22..22..
    11...11.11..11..`));
  tiles.stout_g0.head = [14, 2];

  const BOARLET = `
    ..333333...
    .344333333.
    333533333#3
    23333322332
    .27777222..
    .2.2..2.2..
    .1.1..1.1..`;
  O('stout_g1', 5, 6, 'coat', 'full', BOARLET, legs(BOARLET, `
    ..22..22...
    .1..1.1..1.`));
  tiles.stout_g1.head = [10, 2];

  const GIANT = `
    .............333..
    ............3#332.
    ............33322.
    ............332...
    ...........3332...
    ...........332....
    ..........3332....
    ...33333333332....
    .3444333333332....
    34443353333322....
    34433333533222....
    33333333322222....
    23333333222221....
    .277777777722.....
    ..22.22..22.22....
    ..22.22..22.22....
    ..22.22..22.22....
    ..11.11..11.11....`;
  O('giant_g0', 8, 17, 'coat', 'full', GIANT, legs(GIANT, `
    ..22.22..22.22....
    .22..22..22..22...
    .22...22.22..22...
    .11...11.11...11..`));
  tiles.giant_g0.head = [14, 0];

  const HOPPER = `
    .....3.3
    .....3.3
    ....333.
    .3333#3.
    3333332.
    3222772.
    .11..11.`;
  O('hopper_g0', 4, 6, 'coat', 'full', HOPPER, `
    ......33
    .....333
    ..3333#3
    .333332.
    3227772.
    1.....1.
    ........`);
  tiles.hopper_g0.head = [6, 1];

  const SHELLED = `
    ...6776...
    ..678876..
    .66787766.
    5667766533
    .2555522#3
    .1..1.1...`;
  O('shelled_g0', 5, 5, 'coat', 'full', SHELLED, legs(SHELLED, `
    ..1.1..1..`));
  tiles.shelled_g0.head = [9, 3];

  O('beetle_g0', 3, 4, 'coat', 'full', `
    .2772.1
    2788723
    2677622
    .2662.1
    1.1.1..`, `
    .2772.1
    2788723
    2677622
    .2662.1
    .1.1.1.`);
  tiles.beetle_g0.head = [6, 1];

  O('crawler_g0', 4, 2, 'coat', 'drop', `
    ..33....
    .3223.33
    32..333#`, `
    ........
    .333333.
    3222223#`);
  tiles.crawler_g0.head = [7, 1];

  O('flyer_g0', 5, 6, 'coat', 'full', `
    ...44......
    ..4433.....
    ..43333....
    ...33333.33
    .553333333#
    5..2333322.
    ....222....`, `
    ...........
    .........33
    .553333333#
    5..3333322.
    ..43332....
    ..4332.....
    ...22......`);
  tiles.flyer_g0.head = [10, 3];

  O('swimmer_g0', 4, 4, 'coat', 'drop', `
    3....33..
    33.33333.
    .3333333#
    33.27772.
    3....22..`, `
    .3...33..
    .3.33333.
    .3333333#
    .3.27772.
    .3...22..`);
  tiles.swimmer_g0.head = [8, 2];

  const BIPED = `
    ..333..
    ..3#3..
    ..332..
    ...3...
    .33333.
    3.333.3
    3.377.2
    2.377.2
    ..333..
    ..3.3..
    ..2.2..
    ..2.2..
    .11.11.`;
  O('biped_g0', 3, 12, 'coat', 'full', BIPED, legs(BIPED, `
    ..3.3..
    .2...2.
    .2...2.
    11...11`));
  tiles.biped_g0.head = [3, 0];

  // ── things pinned to an animal's head or back, chosen by its traits ──
  T('horn_g0', 1, 3, null, `
    x..x
    xw.w
    .ww.
    .ww.`);
  T('antler_g0', 3, 5, null, `
    x.x.x.x
    xwx.xwx
    .wx.xw.
    ..w.w..
    ..www..
    ...w...`);
  T('tusk_g0', 0, 0, null, `
    .x
    xw`);
  T('crest_g0', 2, 2, 'coat', `
    7.8.7
    67876
    .666.`);
  T('spines_g0', 4, 2, 'coat', `
    8.8.8.8.8
    7.7.7.7.7
    666666666`);

  // ── what animals leave behind ──
  O('carcass_g0', 5, 4, 'coat', 'drop', `
    ...3333....
    .33?T?333..
    3??T?T?33#.
    .2?T?T?22..
    ..22222....`);
  O('bones_g0', 4, 3, null, 'drop', `
    .T.T.T..
    TxTxTx.T
    .w.w.w.x
    ......w.`);
  O('egg_g0', 2, 3, null, 'drop', `
    .x..x
    xwxxw
    xwxww
    .w.w.`);
  O('nest_g0', 4, 3, null, 'drop', `
    ..x.xx...
    =&xwxw&=.
    &=&&&&=&=
    .&=&=&&=.`);
  T('burrow_g0', 3, 3, 'ground', `
    .33333.
    3%%%%%3
    2#%%%#2
    .22222.`);
  T('dung_g0', 1, 1, null, `
    .&.
    &%&`);
  T('track_g0', 8, 15, 'ground', `
    ................
    ..1.............
    .1..............
    ......1.........
    .....1..........
    ..........1.....
    .........1......
    ..............1.
    .............1..
    ................
    ...1............
    ..1.....1.......
    .......1....1...
    ...........1....
    ................
    ................`);
  // a worn path: where many feet pass, the ground shows through. Drawn like a ground tile.
  T('path_g0', 8, 15, 'ground', `
    ................
    ................
    ....33....3.....
    ..3333333333333.
    3333343333333333
    3343333333433333
    3333333333333343
    3333334333333333
    3433333333343333
    3333333433333333
    .33333333333333.
    ...3....333.....
    ................
    ................
    ................
    ................`);
  // loose objects a clever animal could pick up later
  T('stone_g0', 1, 2, null, `
    .AB.
    zAAz
    yzzy`);
  T('stick_g0', 3, 1, null, `
    ....=&.
    ==&&&..`);
  T('bone_g0', 2, 1, null, `
    x...x
    xwwwx`);

  // ── animals at country level (8 by 8 per cell) ──
  T('walker_c0', 2, 3, 'coat', `
    ...3#
    3333.
    2772.
    1..1.`, `
    ...3#
    3333.
    2772.
    .11..`);
  T('stout_c0', 3, 3, 'coat', `
    .3333.
    33333#
    277722
    1.1.1.`, `
    .3333.
    33333#
    277722
    .1.1.1`);
  T('giant_c0', 3, 6, 'coat', `
    .....3#
    .....3.
    ....33.
    .33333.
    333333.
    27772..
    1.1.1..`, `
    .....3#
    .....3.
    ....33.
    .33333.
    333333.
    27772..
    .1.1.1.`);
  T('small_c0', 1, 1, 'coat', `
    3#
    11`, `
    3#
    1.`);
  T('flyer_c0', 2, 2, 'coat', `
    4.4..
    .33#.
    .....`, `
    .....
    .33#.
    4.4..`);
  T('swimmer_c0', 2, 1, 'coat', `
    3.33
    .33#`, `
    .333
    3.3#`);
  T('biped_c0', 1, 4, 'coat', `
    .3.
    .#.
    333
    .3.
    1.1`, `
    .3.
    .#.
    333
    .3.
    .11`);
  T('carcass_c0', 2, 1, 'coat', `
    .3?T
    2?T2`);
  T('conifer_c0', 2, 8, 'leaf', `
    ..4..
    ..3..
    .321.
    .421.
    34211
    .321.
    34211
    .1&1.
    ..&..`);
  T('conifer_c1', 2, 6, 'leaf', `
    ..4..
    .32..
    .421.
    3421.
    .3211
    34211
    ..&..`);
  T('broadleaf_c0', 3, 8, 'leaf', `
    ..343..
    .34432.
    3443221
    3432211
    2322111
    .22111.
    ..1&1..
    ...&...
    ..%&%..`);
  T('broadleaf_c1', 4, 7, 'leaf', `
    .343.34.
    34432432
    34322221
    23222111
    .221111.
    ...&1...
    ...&....
    ..%&%...`);
  T('broadleaf_c2', 2, 7, 'leaf', `
    .343.
    34432
    34321
    33221
    23211
    .211.
    ..&..
    .%&%.`);
  // ── animals at map level: one or a few specks per cell, coloured by coat ──
  T('animal_m0', 2, 3, 'coat', `
    ....
    .3..
    ....
    ....`);
  T('herd_m0', 2, 3, 'coat', `
    .3..
    ...3
    3...
    ..3.`);


  // ───────────────────────── Ground cover: what low plants do to the ground itself ─────────────────────────
  // Moss, grass and herbs turn the ground green; tufts and flowers are then drawn on top. These are
  // opaque ground tiles drawn with the plant's leaf ramp and dithered against the bare ground by cover.
  const TURF = `
    2222322222222232
    2232222223222222
    2222221222232222
    2322222222222122
    2222232222222222
    2122222232222322
    2222222222122222
    2223222222222224
    2222222322223222
    2222122222222221
    2322222222322222
    2222223222222232
    2212222224212222
    2222232222222222
    2222222212223222
    2322222222222222`;
  T('turf_g0', 8, 15, 'leaf', TURF);
  T('turf_g1', 8, 15, 'leaf', slide(TURF, 5, 7));
  T('turf_c0', 4, 7, 'leaf', `
    22322222
    22222232
    21222222
    22223222
    32222212
    22222222
    22322322
    22212222`);
  T('turf_m0', 2, 3, 'leaf', `
    2232
    2222
    3221
    2222`);
  T('turf_m1', 2, 3, 'leaf', `
    2222
    2322
    2223
    1222`);
  // Woods seen from far off: a solid canopy, not single trees.
  T('canopy_m0', 2, 3, 'leaf', `
    2343
    3432
    2321
    1211`);
  T('canopy_m1', 2, 3, 'leaf', `
    3432
    4322
    3213
    2121`);
  T('needle_m0', 2, 3, 'leaf', `
    2142
    1321
    4213
    3121`);
  T('needle_m1', 2, 3, 'leaf', `
    1421
    3212
    2142
    1321`);
  T('scrub_m0', 2, 3, 'leaf', `
    2232
    2341
    1322
    2212`);


  // ───────────────────────── Height: ledges and cliff faces ─────────────────────────
  // Land is drawn in steps of height. Where a cell stands a step higher than the cell below it on
  // screen, the lower cell shows a cliff face along its top; a two-step drop stacks two faces.
  // The higher cell gets a lit rim along its upper and left edges and a dark line on its right.
  T('cliff_g0', 8, 5, 'ground', `
    1111111111111111
    2121221212212122
    1212112121121211
    1121211212112121
    1111111111111111
    .1.1.1.1.1.1.1.1`);
  T('cliff_g1', 8, 5, 'ground', `
    1111111111111111
    2212121221212121
    1121212112121212
    1212121121211211
    1111111111111111
    1.1.1.1.1.1.1.1.`);
  T('rim_g0', 8, 0, 'ground', `
    3343333433334333`);
  T('side_g0', 0, 15, 'ground', `
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1
    1`);
  T('cliff_c0', 4, 2, 'ground', `
    11111111
    21212121
    .1.1.1.1`);
  T('rim_c0', 4, 0, 'ground', `
    33433343`);
  T('cliff_m0', 2, 0, 'ground', `
    1111`);
  T('rim_m0', 2, 0, 'ground', `
    3343`);

  const ART = { pal, ramps, tiles };
  if (typeof window !== 'undefined') window.FICKLE_ART = ART;
  if (typeof module !== 'undefined') module.exports = ART;
})();
