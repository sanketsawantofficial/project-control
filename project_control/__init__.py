"""KreZ Control: a phone-sized control deck for OBS Studio.

The product name lives in APP_NAME and nowhere else, so renaming the product is a
one-line change. "project_control" is only the name of this folder; users never see it.
"""

APP_NAME = "KreZ Control"
# The folder for settings on the laptop. Not the product name, so a rename keeps settings.
DATA_FOLDER = "project-control"
__version__ = "0.13.0"

# Version of the messages between phone and laptop. A phone and a laptop that
# disagree say "update" instead of breaking.
PROTOCOL_VERSION = 1
