"""Rebuild offline place names from the GeoNames cities15000.zip dump."""
import sys, zipfile, re
from pathlib import Path
from datetime import date

with zipfile.ZipFile(sys.argv[1]) as z, Path('src/cities.tsv').open('w', encoding='utf8', newline='\n') as out:
    for line in z.read('cities15000.txt').decode('utf8').splitlines():
        r = line.split('\t')
        names = [n for n in r[3].split(',') if re.fullmatch('[\u4e00-\u9fff]{2,12}', n)]
        name = min(names,key=len) if names else r[1]
        print(r[4], r[5], name, r[8], r[2] or r[1], sep='\t', file=out)
    print(z.getinfo('cities15000.txt').date_time)
