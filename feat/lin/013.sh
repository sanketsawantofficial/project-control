# limit=100
Obs SetCurrentProgramScene '{"sceneName":"BRB"}'; sleep 2; Obs GetInputMute '{"inputName":"Mic/Aux"}'; KS ran; P brb; Obs SetCurrentProgramScene '{"sceneName":"Gameplay"}' SetInputMute '{"inputName":"Mic/Aux","inputMuted":false}'
