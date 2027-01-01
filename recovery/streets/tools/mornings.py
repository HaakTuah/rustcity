"""The open household PR uses the earlier world. No change to its Wasm or saves."""
HEAD='b417233164fd963c3fe8b6899737c7fbf67887cb'
GAME='f79d5d2eb8d728651cf075bbdb04f87cd372bc98b99911e3736745f39a62e362'
WASM='12795aaac367cc697442f6bc482efe8af14459903cbc5f1f0d1c96f8b74cbe27'
def between(raw,a,b,value):
    assert raw.count(a)==raw.count(b)==1
    return raw[:raw.index(a)]+value+raw[raw.index(b):]
def data(raw):
    text=raw.decode('utf-8')
    text=between(text,'Road inventory ©','No endorsement','')
    text=between(text,'The 18 Røst experimental','The same files','')
    text=text.replace('the graph changes, game-specific map tables, models and the Røst variants.',
                      'their road networks, game-specific map tables and models.')
    assert not any(x in text for x in ['thresholds.tsv','layers.bin','variants','road inventory','VegBilder'])
    return text.encode()
def keys(raw):
    raw=between(raw,' explore:[',' pairs:[',""" explore:[
  ['Turn left','ArrowLeft',1],['Forward','KeyW',1],['Turn right','ArrowRight',1],
  ['Go left','KeyA',1],['Back','KeyS',1],['Go right','KeyD',1],
  ['Fly up','KeyE',1],['Aim','KeyG'],['Fly down','KeyQ',1]],
 home:[
  ['Buildings','KeyU'],['People','KeyP'],['Enter','Enter'],
  ['Aim','KeyG'],['Pick roof','KeyR'],['History','KeyY'],
  ['Close','Escape'],['+15 min','Period'],['Play / pause','Space']],
""")
    raw=between(raw,' trip:[',' more:[',""" trip:[
  ['Person 1','Digit1'],['Follow','KeyF'],['Person 2','Digit2'],
  ['Close','Escape'],['Inside','KeyH'],['Journal','KeyJ'],
  ['Play / pause','Space'],['+15 min','Period'],['People','KeyP']],
""")
    raw=between(raw," explore:'"," pairs:'",""" explore:'Fly to a building. Under Homes, tap Aim and Pick roof, then Enter. Use People to choose a different pair.',
 home:'Tap Aim, wait, then Pick roof and Enter. Inside, tap History. Tap People to meet your neighbours.',
""")
    raw=between(raw," trip:'"," more:'",""" trip:'Inside a home select a resident and tap Follow. Start time to watch them go. Tap Inside to return home.',
""")
    raw=raw.replace('For the street study switch to Explore.','Each town has a separate save.')
    return raw.replace("panel('explore')\nget('info')","panel('home')\nget('info')")
def page(raw):
    raw=raw.replace('RustCity · The island and the valley','RustCity · Household preview')
    raw=raw.replace('Røst &nbsp; / &nbsp; Longyearbyen','Household preview &nbsp; / &nbsp; '+HEAD[:8])
    raw=raw.replace('>Journeys</button>','>Follow</button>')
    raw=raw.replace('The game opens at Røst kirke, looking across the grass to the wooden church and its front steps.',
                    'A view of the islands and bridges of Røst. The first screen offers a choice of 250 households.')
    raw=raw.replace('Start with <b>Tour</b> to see the island, or open <b>Homes</b> and tap <b>Leave street</b> once to meet a household.',
                    'Fly over the islands and bridges, or open <b>Homes</b> to meet a household.')
    raw=between(raw,'<h2>Explore Røst</h2>','<h2>Leave home 23 alone</h2>',"""<h2>Household preview · b4172331</h2>
<p>Play the morning in the two original towns. For the street study and the latest game use <a href="../">RustCity</a>. This preview keeps separate saves.</p>
<p>Hold the Explore keys to fly. On a keyboard use WASD and arrows, Q and E for height. G aims, R picks a roof and Enter takes you inside. Press P for People, Y for plans, F to follow someone and H to return inside.</p>
""")
    raw=raw.replace('tap <b>Leave street</b> once (O), then <b>People</b>', 'tap <b>People</b>')
    raw=raw.replace('use O, G, R, Enter','use G, R, Enter')
    raw=raw.replace('The 18-site study uses inferred outdoor stairs and revised approach routes.', 'Roofs, paths and access are estimates.')
    raw=raw.replace('Road inventory © Statens vegvesen, NLOD. ','')
    assert not any(t in raw for t in ['KeyO','tap <b>Leave street','the 18-site','NVDB'])
    return raw
