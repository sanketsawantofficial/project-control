# limit=200
C 1206 758 1 .5; C 1190 100 1 1; KS edit; C 508 260 1 1; KS picked
D=~/.config/project-control/pc/deck.json; lab() { python3 -c "import json;d=json.load(open('$D'.replace('~','')));print([k['label'] for k in d['profiles'][0]['pages'][0]['keys']])"; }; ls ~/.config/project-control; lab
C 1180 204 1 .3; xdotool key ctrl+a; sleep .3; xdotool type --delay 120 "Tea Time"; sleep 1; KS typed; lab
xdotool key ctrl+a; sleep .3; xdotool type --delay 15 "Night show"; sleep 1; KS typed2; lab
