# limit=1500
# A real Home Assistant, with its own demo lights, driven by the PC app's code
Get; sudo rm -rf /tmp/ha2; mkdir -p /tmp/ha2; printf 'default_config:\ndemo:\n' > /tmp/ha2/configuration.yaml
docker run -d --name ha --network host -v /tmp/ha2:/config ghcr.io/home-assistant/home-assistant:stable > /dev/null 2>&1; for i in $(seq 1 90); do curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:8123/api/onboarding | grep -q 200 && break; sleep 2; done; docker exec ha python3 -c "import homeassistant.const as c; print('Home Assistant', c.__version__)"
code=$(curl -s -X POST http://127.0.0.1:8123/api/onboarding/users -H 'Content-Type: application/json' -d '{"client_id":"http://127.0.0.1:8123/","name":"t","username":"t","password":"t-test-1234","language":"en"}' | python3 -c 'import json,sys; print(json.load(sys.stdin)["auth_code"])')
tok=$(curl -s -X POST http://127.0.0.1:8123/auth/token -d "grant_type=authorization_code&code=$code&client_id=http://127.0.0.1:8123/" | python3 -c 'import json,sys; print(json.load(sys.stdin)["access_token"])'); sleep 20
echo "token ${#tok} letters"; curl -s http://127.0.0.1:8123/api/states -H "Authorization: Bearer $tok" | python3 -c 'import json,sys; print([(s["entity_id"],s["state"]) for s in json.load(sys.stdin) if s["entity_id"].split(".")[0] in ("light","switch","scene","script","media_player")][:14])'
mkdir -p $W/pc/apps/tests; cat > $W/pc/apps/tests/real_ha.rs <<'R'
use deck_apps::{check, homeassistant, Connection};
#[tokio::test]
async fn real() {
    let at = Connection { host: "127.0.0.1".into(), port: 8123, token: std::env::var("HA").unwrap() };
    for s in check::homeassistant(&at).await { println!("check: {} {}", s.ok, s.words); }
    for (service, thing) in [("light.toggle", "light.bed_light"), ("light.toggle", "light.bed_light"), ("light.turn_on", "light.kitchen_lights"), ("switch.toggle", "switch.decorative_lights"), ("homeassistant.toggle", "light.ceiling_lights"), ("light.toggle", "light.nothing_here"), ("nonsense.go", "light.bed_light")] {
        let t = std::time::Instant::now();
        println!("{service} {thing}: {:?} in {} ms", homeassistant::run(&at, service, thing).await, t.elapsed().as_millis());
    }
    let wrong = Connection { token: "wrong".into(), ..at };
    println!("wrong token: {:?}", homeassistant::run(&wrong, "light.toggle", "light.bed_light").await);
    for s in check::homeassistant(&wrong).await { println!("check, wrong token: {} {}", s.ok, s.words); }
}
R
cd $W/pc; HA=$tok cargo test --locked -p deck-apps --test real_ha -- --nocapture 2>&1 | grep -v "Compiling\|Download" | tail -24; docker rm -f ha > /dev/null; rm -f $W/pc/apps/tests/real_ha.rs
