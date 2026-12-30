# Tchaikovsky, Op 71a, IIb, Jurgenson plate 17668, Sibley PDF pp 48-51, 54.
# One voice, reduced octaves. Each 2/4 bar has eight sixteenth-note slots.
# A dash extends a note. Dots are rests. Bass notes fill the opening gaps.
intro = [
    'E3 - E4 - E3 - F#4 -',
    'E3 - G4 - E3 - D#4 -',
]
theme = [
    'E3 - G5 E5 G5 - F#5 -',
    'D#5 - E5 - D5 D5 D5 -',
    'C#5 C#5 C#5 - C5 C5 C5 -',
    'B4 E5 C5 E5 B4 - . .',
]
answer = [
    'G3 - G4 E4 G4 - F#4 -',
    'C5 - A4 - G5 G5 G5 -',
    'F5 F5 F5 - E5 E5 E5 -',
    'D#5 F#5 E5 F#5 D#5 - . .',
]
# Letter A and the closing flourish. Keep the high notes in speaker range.
cadence = [
    'B3 - E5 C#5 E5 - D#5 -',
    'A3 - D5 B4 D5 - C#5 -',
    'G3 - C5 A4 C5 - B4 -',
    'F#3 - B4 D#5 F#5 B5 E5 -',
]
# Alternate the celesta figure with a low response in place of the strings.
bridge = [
    'E3 C#5 F#3 D#5 G3 F5 A3 F#5',
    'B3 G5 A3 F#5 G3 D#5 . .',
    'B3 A3 A3 A3 A3 A3 B3 C4',
    'B3 A3 G3 A3 G3 - B3 -',
]
verse = theme + answer + theme + cadence
fairy = intro * 2 + verse + bridge * 2 + verse
songs = {'FAIRY': ('Dance of the Sugar Plum Fairy', fairy, 7)}

def divisor(note):
    name = note[:-1]
    midi = 12 * (1 + int(note[-1])) + 'C C# D D# E F F# G G# A A# B'.split().index(name)
    return round(2457600 / (440 * 2 ** ((midi - 69) / 12)))
