"""Build a Model 100 CO with the sibling GTDVI Intel-syntax assembler."""
import sys, struct, hashlib
from pathlib import Path
import layout, crt
sys.path[:0]=['../GTDVI','../DVI-Scroll']
import build as asm
import stock

rom=Path('../rust-m100-core/roms/dvi')
crt.load(rom/'m17.rom')
disk=(rom/'DVI.DAT').read_bytes()
assert stock.rebuild(disk,stock.compile_stock()[0])==disk
assert hashlib.sha256((rom/'m40.rom').read_bytes()).hexdigest()=='08c84138e082ce31cfc226dce3268edc6e911180bad63961fec00397b122527b'
out=Path('build')
out.mkdir(exist_ok=True)
base=0xc000
labels=dict(desired=0xcc00,saved=0xcee0,trials=0xcee2,count=0xcee3,keys=0xcee4)
data=dict(test40=b'\x1bc\x1bQ'+bytes(range(128,256)),setup=b'\x1bd\x1bQ\x1bU\x1bV',restore=b'\x1bW\x1bq\x1bE\x1bU\x1bP',
          fullsetup=b'\x1bH')
tests=dict(baseline=b'',single=b'A',position=layout.pos(12,28),
           switches=b'\x1bp\x1bq',inverse=b'\x1bp  \x1bq',solid=b'\xef\xef',span24=b'X'*24,
           sequential=b'S'*64,clear=b'\x1bE',extended=bytes(range(128,256)),
           panel=layout.compile_screen(layout.layout('dock')))
source='\n'.join(Path('src/'+name+'.asm').read_text() for name in ['probe','dvi','render'])
# The differential renderer uses the same cursor helper as the game.
dock=Path('src/dock.asm').read_text()
source+=dock[dock.index('cursor:'):dock.index('number:')]
for name,stream in tests.items():
    source+=f'{name}:\n LXI H,{name}_data\n CALL stream\n{name}_end:\n JMP fence\n'
    data[name+'_data']=stream
for name,stream in data.items():
    assert 0 not in stream
    source+=name+':\n.hex '+stream.hex()+'00\n'
# First five entries erase harmless empty cells on entry.
offsets=bytes(5)+bytes(y*12+x for i in range(84) for x,y in layout.frame(i))
source+='frames:\n.hex '+offsets.hex()+'\n'
code=bytearray(base)
refs=[]
asm.assemble(source,code,labels,'',refs)
for addr,width,_,sym in refs:
    value=labels[sym] if sym in labels else int(sym,0)
    code[addr:addr+width]=value.to_bytes(width,'little')
assert len(code)<=labels['desired']
body=code[base:]
(out/'PROBE.CO').write_bytes(struct.pack('<HHH',base,len(body),base)+body)
(out/'probe.map').write_text(''.join(f'{k} {v:04x}\n' for k,v in labels.items()))
print('Stock Z80 loader and payload match. CO body',len(body),'bytes, end',hex(len(code)-1))
