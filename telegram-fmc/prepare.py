import pathlib, shutil, sys, re
root=pathlib.Path(sys.argv[1]).resolve()
here=pathlib.Path(__file__).parent
sdk=root/'sdk'
dest=sdk/'examples'/'telegram-notify'
shutil.copytree(sdk/'examples'/'vibration-lab',dest)
manifest=dest/'Cargo.toml'
manifest.write_text(manifest.read_text().replace('vibration-lab','telegram-notify')+'\ntest = false\n')
shutil.rmtree(dest/'src')
shutil.copytree(here/'src',dest/'src')
shutil.copyfile(here/'icon.svg',dest/'icon.svg')
workspace=sdk/'Cargo.toml'
s,n=re.subn(r'(members\s*=\s*\[)',r'\1\n    "examples/telegram-notify",',workspace.read_text(),count=1)
assert n
workspace.write_text(s)
