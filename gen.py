RAIN_H = 320
KEY_W = 40
KEY_H = 40
KEY_KEY_GAP_X = 2
KEY_KEY_GAP_Y = 2
KEY_RAIN_GAP = 2
KEY_BORDER = 4
SECONDARY_RAIN_GAP = 4
RAIN_SPEED = 320
SCALE = 1.0

KEYS = [
  [15, "Tab"],
  [2, "1"],
  [3, "2"],
  [18, "E"],
  [25, "P"],
  [13, "="],
  [14, "Back"],
  [43, "\\\\"],
  [6, ""],
  [0, ""],
  [0, ""],
  [0, ""],
  [0, ""],
  [0, ""],
  [0, ""],
  [0, ""],
]

RB = '''
radius = 4
'''

RAIN_STYLE_ON = '''
fill_color = [255, 255, 255, 255]
''' + RB

RAIN_STYLE_OFF = '''
fill_color = [255, 255, 255, 255]
''' + RB

SEC_RAIN_STYLE_ON = '''
fill_color = [127, 127, 127, 255]
''' + RB

SEC_RAIN_STYLE_OFF = '''
fill_color = [127, 127, 127, 255]
''' + RB

KB = '''
radius = 8
border_width = 2
'''

KEY_STYLE_ON = '''
fill_color = [0, 0, 0, 100]
border_color = [0, 0, 0, 255]
''' + KB

KEY_STYLE_OFF = '''
fill_color = [255, 255, 255, 100]
border_color = [255, 255, 255, 255]
''' + KB

NAME_STYLE_ON = '''
color = [127, 127, 127, 255]
'''

NAME_STYLE_OFF = '''
color = [255, 255, 255, 255]
'''

with open('8.toml', 'w', encoding='utf-8') as fw:
  fw.write('device = "/dev/input/by-id/usb-BY_Tech_USB_Keyboard-event-kbd"\n')
  width = KEY_W * 8 + KEY_KEY_GAP_X * 7
  height = RAIN_H + KEY_H * 2 + KEY_KEY_GAP_Y + KEY_RAIN_GAP
  fw.write(f'size = [{width}, {height}]\n')
  fw.write(f'scale = {SCALE}\n')
  
  for i in range(16):
    key, name = KEYS[i]
    ix = i % 8
    iy = i // 8
    x = ix * (KEY_W + KEY_KEY_GAP_X)
    y = RAIN_H + iy * (KEY_H + KEY_KEY_GAP_Y) + KEY_RAIN_GAP
    fw.write(f'[[widgets]]\n')
    fw.write(f'type = "rectangle"\n')
    fw.write(f'condition = [false, {key}]\n')
    fw.write(f'pos = [{x}, {y}]\n')
    fw.write(f'size = [{KEY_W}, {KEY_H}]\n')
    fw.write(KEY_STYLE_OFF)
    fw.write('\n')
    fw.write(f'[[widgets]]\n')
    fw.write(f'type = "rectangle"\n')
    fw.write(f'condition = [true, {key}]\n')
    fw.write(f'pos = [{x}, {y}]\n')
    fw.write(f'size = [{KEY_W}, {KEY_H}]\n')
    fw.write(KEY_STYLE_ON)
    fw.write('\n')

    name_x = x + KEY_BORDER
    name_y = y + KEY_BORDER
    name_w = KEY_W - KEY_BORDER * 2
    name_h = KEY_H - KEY_BORDER * 2
    fw.write(f'[[widgets]]\n')
    fw.write(f'type = "text"\n')
    fw.write(f'text = "{name}"\n')
    fw.write(f'condition = [false, {key}]\n')
    fw.write(f'pos = [{name_x}, {name_y}]\n')
    fw.write(f'size = [{name_w}, {name_h}]\n')
    fw.write(f'layer = 1\n')
    fw.write(NAME_STYLE_OFF)
    fw.write('\n')
    fw.write(f'[[widgets]]\n')
    fw.write(f'type = "text"\n')
    fw.write(f'text = "{name}"\n')
    fw.write(f'condition = [true, {key}]\n')
    fw.write(f'pos = [{name_x}, {name_y}]\n')
    fw.write(f'size = [{name_w}, {name_h}]\n')
    fw.write(f'layer = 1\n')
    fw.write(NAME_STYLE_ON)
    fw.write('\n')
    
    if iy:
      style_on = SEC_RAIN_STYLE_ON
      style_off = SEC_RAIN_STYLE_OFF
      dx = SECONDARY_RAIN_GAP
      layer = 1
    else:
      style_on = RAIN_STYLE_ON
      style_off = RAIN_STYLE_OFF
      dx = 0
      layer = 0
      
    rain_x = ix * (KEY_W + KEY_KEY_GAP_X) + dx
    rain_y = 0
    rain_w = KEY_W - dx * 2
    rain_h = RAIN_H
    
    fw.write('[[widgets]]\n')
    fw.write('type = "rain"\n')
    fw.write(f'pos = [{rain_x}, {rain_y}]\n')
    fw.write(f'size = [{rain_w}, {rain_h}]\n')
    fw.write(f'key = {key}\n')
    fw.write(f'condition = false\n')
    fw.write(f'speed = {RAIN_SPEED}\n')
    if layer: fw.write('layer = 1\n')
    fw.write(style_off)
    fw.write('\n')
    fw.write('[[widgets]]\n')
    fw.write('type = "rain"\n')
    fw.write(f'pos = [{rain_x}, {rain_y}]\n')
    fw.write(f'size = [{rain_w}, {rain_h}]\n')
    fw.write(f'key = {key}\n')
    fw.write(f'condition = true\n')
    fw.write(f'speed = {RAIN_SPEED}\n')
    if layer: fw.write('layer = 1\n')
    fw.write(style_on)
    fw.write('\n')
    
