from pathlib import Path
import re

root = Path(__file__).resolve().parents[1]
profile = root / 'config/native-keys.contextual.txt'
entries = {}
for line in profile.read_text().splitlines():
    line = line.split('#', 1)[0].strip()
    if not line:
        continue
    key, value = (part.strip() for part in line.split('=', 1))
    key = key.lower()
    assert key not in entries, key
    if '@' in key:
        assert key.rsplit('@', 1)[1] in ('foot', 'vehicle') and '|' not in value, key
    play, _, menu = value.partition('|')
    groups = tuple([a.strip() for a in group.split(',') if a.strip()] for group in (play, menu))
    assert any(groups) and all(re.fullmatch(r'(INPUT|VERTEX)_[A-Z0-9_]+', a) for group in groups for a in group), key
    entries[key] = groups
expected = {'w@foot':'INPUT_MOVE_UP_ONLY','w@vehicle':'INPUT_VEH_CAR_ACCELERATE','s@vehicle':'INPUT_VEH_CAR_BRAKE','ctrl@foot':'INPUT_DUCK','rightctrl@foot':'INPUT_DUCK','shift@foot':'INPUT_SPRINT','space@foot':'INPUT_JUMP','space@vehicle':'INPUT_VEH_HANDBRAKE','r@foot':'INPUT_RELOAD','r@vehicle':'INPUT_VEH_RELOAD','h@vehicle':'INPUT_VEH_HEADLIGHT_NEXT','g@vehicle':'INPUT_VEH_HORN','leftclick@foot':'INPUT_ATTACK','rightclick@foot':'INPUT_AIM','leftclick@vehicle':'INPUT_VEH_CAR_ATTACK','arrowleft@vehicle':'INPUT_VEH_INDICATOR_LEFT','arrowright@vehicle':'INPUT_VEH_INDICATOR_RIGHT','v@foot':'INPUT_NEXT_CAMERA','m@foot':'INPUT_MAP'}
expected.update({'tab@foot':'INPUT_OPEN_WHEEL_MENU','tab@vehicle':'INPUT_OPEN_WHEEL_MENU','wheelup@foot':'INPUT_RADIAL_MENU_SLOT_NAV_NEXT','wheeldown@foot':'INPUT_RADIAL_MENU_SLOT_NAV_PREV','wheelup@vehicle':'INPUT_RADIAL_MENU_SLOT_NAV_NEXT','wheeldown@vehicle':'INPUT_RADIAL_MENU_SLOT_NAV_PREV'})
for key, action in expected.items():
    assert entries[key][0][0] == action, (key, action)
old = set(re.findall(r'(?:INPUT|VERTEX)_[A-Z0-9_]+', (root/'config/native-keys.default.txt').read_text()))
new = {a for groups in entries.values() for group in groups for a in group}
assert old <= new, old - new
named = set((root/'config/native-actions.txt').read_text().splitlines())
mapped = {action for action in new if action.startswith('INPUT_')}
assert len(named) == 460, len(named)
assert mapped == named, (sorted(named - mapped), sorted(mapped - named))
assert len(entries) == 120, len(entries)
print(f'PASS: {len(entries)} binding entries, {len(mapped)}/{len(named)} named title actions, {len(new - mapped)} runtime meta-actions; retained {len(old)} default names; {len(expected)} primary priorities verified')
