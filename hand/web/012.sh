pip3 install -q --break-system-packages zxing-cpp pillow opencv-python-headless 2>&1 | tail -1
git -C ~/work/project-control/project-control fetch -q --depth 1 origin walk-results/pc && cd /tmp && rm -rf pcs && mkdir pcs && git -C ~/work/project-control/project-control archive FETCH_HEAD 037-01-scan.png 037-03-after.png | tar x -C pcs
python3 - <<'E'
import zxingcpp,cv2
for f in ['pcs/037-01-scan.png','pcs/037-03-after.png']:
    im=cv2.imread('/tmp/'+f);r=zxingcpp.read_barcodes(im);print(f,[ (x.text[:300],x.symbology_identifier if hasattr(x,'symbology_identifier') else '') for x in r], cv2.QRCodeDetector().detectAndDecode(im)[0][:80])
E
