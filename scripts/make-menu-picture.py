# make-menu-picture.py SHOTS_DIR: docs/x3vice-menu.png (the README's picture) from the pages the menu
# renders itself, so it shows the menu as it is now. Needs Pillow. First:
#   X3VICE_SHOTS=<SHOTS_DIR> cargo test --release --lib dump_shots
import os, sys
from PIL import Image

shots = sys.argv[1]
out = Image.new('RGB', (860, 800))
for i, page in enumerate(('main', 'handling')):  # each 1920x1080 with the panel at the left; the ground runs top to bottom
    out.paste(Image.open(os.path.join(shots, page + '.bmp')).convert('RGB').crop((90, 40, 520, 840)), (430 * i, 0))
out.save(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'docs', 'x3vice-menu.png'))
