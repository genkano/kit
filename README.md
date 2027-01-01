# Écrire une extension de Genkano

Une extension ajoute une fonction à [Genkano](https://github.com/Genkano/genkano) : un crate Rust, compilé en WebAssembly. Elle voit la maison à travers `genkano-kit`, et seulement ce que la personne a accepté.

Ce dépôt contient un modèle à copier et deux exemples. La bibliothèque `genkano-kit` reste avec l'application, pour que les deux changent ensemble : `Cargo.toml` la prend dans une version publiée de Genkano.

## Commencer

1. Copier le dossier `template` dans un nouveau dépôt.
2. Changer le nom du crate dans `Cargo.toml`, la fiche `manifest.json`, puis le programme `src/lib.rs`.
3. Compiler :

   ```sh
   rustup target add wasm32-wasip2
   cargo build --release --target wasm32-wasip2
   ```

4. Installer le programme de `target/wasm32-wasip2/release` depuis l'écran « Extensions » de Genkano. La maison simulée suffit pour essayer.

Garder `Cargo.lock` dans le dépôt : le magasin compile avec les mêmes versions.

## Les exemples

| Dossier | Ce qu'elle fait |
| --- | --- |
| `examples/window-heating` | Baisse le chauffage d'une pièce à 7 °C quand sa fenêtre reste ouverte plus d'une minute, puis remet la température d'avant. La fenêtre et le radiateur doivent être placés dans la même pièce du plan. |
| `examples/heat-shield` | Ferme les volets à 10 % une fois par jour, quand il fait déjà 24 °C et que la météo annonce 28 °C ou plus. Elle ne les rouvre pas. L'endroit de la maison doit être réglé. |

Les extensions livrées avec Genkano sont des exemples plus complets : `zigbee`, `matter` et `esphome` apportent des appareils, comme `cast` et `android-tv`, qui sont dans le magasin, `energy` et `history` montrent un écran, `automation` exécute les automatisations. Elles sont dans [le dépôt de l'application](https://github.com/Genkano/genkano/tree/main/extensions).

Une personne garde le dernier mot : un chauffage réglé à la main ou un volet rouvert n'est pas changé de nouveau.

La météo vient d'[Open-Meteo](https://open-meteo.com), gratuit pour un usage non commercial, sous licence CC BY 4.0. Il reçoit l'adresse Internet de la maison et son endroit, à une dizaine de kilomètres près.

## La fiche

`manifest.json` est montrée à la personne avant qu'elle accepte.

```json
{
  "id": "night-light",
  "name": "Veilleuse",
  "version": "0.1.0",
  "description": "Allume les lampes quand quelqu'un passe.",
  "permissions": {
    "read": ["occupancy"],
    "control": ["power"]
  }
}
```

| Permission | Effet |
| --- | --- |
| `read` | Les valeurs que l'extension peut lire et suivre |
| `control` | Les réglages qu'elle peut changer |
| `network` | Les serveurs qu'elle peut joindre, comme `https://api.example.com`. `https://*.example.com` désigne les sous-domaines, et `tls://mqtt.example.com:8883` une connexion ouverte par `sockets` |
| `history` | Avec `true`, le passé des valeurs de `read`, sur deux ans. Seules la température, l'humidité et la consommation sont gardées |
| `place` | L'endroit de la maison, arrondi à 0,1 degré |
| `mqtt` | Les sujets du courtier MQTT qu'elle peut suivre et écrire, comme `zigbee2mqtt/#`, 10 au plus |
| `matter` | Avec `true`, elle peut parler au serveur Matter de la maison, donc à tous ses appareils |
| `esphome` | Avec `true`, elle peut parler aux appareils ESPHome ajoutés par un administrateur |
| `local` | Un genre d'appareils du réseau de la maison, ajoutés un par un par un administrateur : `{"service": "_googlecast._tcp", "ports": [8009]}`, 4 ports au plus. Avec `"identity": true`, l'extension leur montre toujours le même certificat. `"clear": [8001]` ajoute des ports sans chiffrement, `"maker": "Samsung"` ne garde que ce fabricant quand d'autres s'annoncent sous le même nom, `"wake": true` permet de réveiller un appareil, et `"consent": true` dit qu'il demande un accord sur son écran au lieu d'un code. `"announced": true` joint le port que l'appareil annonce, qui change à chaque démarrage : `ports` peut alors être vide. `"model": "AppleTV"` ne garde que les modèles qui commencent ainsi |
| `bluetooth` | Les appareils Bluetooth de ces fabricants, 8 au plus, ajoutés un par un par un administrateur et joints par un relais ESPHome : `{"makers": [171]}`, avec les numéros attribués par le Bluetooth SIG. Ne va pas avec `local`, et demande `"needs": "0.13"` |
| `account` | Un compte en ligne (OAuth 2.0 avec PKCE, ou un formulaire) qu'un administrateur relie : voir plus bas |
| `live` | Les serveurs où ses caméras rencontrent un navigateur, joints par `network::connect`, comme `https://camera.example.com`, sous-domaines compris, 10 au plus. Demande aussi `provide` : voir plus bas |
| `provide` | Avec `true`, elle peut apporter ses propres appareils |
| `automation` | Avec `true`, elle exécute les automatisations, donc elle voit et commande toute la maison, serrures comprises. Une seule extension en marche à la fois |

## Montrer une carte

```rust
let line = cards::line("Dehors", "31 °C");
let button = cards::Button { id: "close".into(), label: "Fermer les volets".into() };
let title = "Fraîcheur".into();
let card = cards::Card { id: "covers".into(), title, lines: vec![line], buttons: vec![button] };
if let Err(refusal) = cards::show(&[card]) {
    log::warning(&format!("Carte refusée : {refusal:?}"));
}
```

Un appui arrive dans `Event::Tapped`, avec l'identifiant de la carte et celui du bouton. `show` remplace toutes les cartes : 6 au plus, avec 8 lignes et 3 boutons chacune. Une ligne `important` est mise en couleur. Tous les membres de la maison voient les cartes et peuvent appuyer : ne pas y écrire un secret.

## Parler plusieurs langues

Une extension écrit ses textes dans une langue, et leur traduction dans sa fiche. Genkano n'a pas à les connaître :

```json
"translations": {
  "en": {
    "Suit et commande un robot.": "Follows and controls a robot.",
    "le robot a refusé la commande ({code})": "the robot refused the command ({code})"
  }
}
```

- Tout ce que l'extension fait afficher peut s'y trouver : sa description, ses réglages, les champs de son compte, et les raisons données à `failed`.
- Une partie qui change est un trou, trois au plus, comme `{code}`. Le reste doit être exactement ce que l'extension envoie.
- Ce que Genkano traduit déjà garde sa traduction. Une phrase que deux extensions traduisent autrement reste dans sa langue d'origine.
- Une maison en 0.7.0 laisse ces traductions de côté et montre le texte d'origine. Une maison plus ancienne refuse la fiche. Pour un écran entier, `Language::say` reste plus simple.

## Montrer un écran

Un écran s'annonce dans la fiche, et apparaît dans la navigation tant que l'extension est en marche. Trois au plus :

```json
"screens": [{ "id": "energy", "title": "Énergie", "icon": "energy", "needs": "consumption" }]
```

`icon` vaut `extension`, `energy` ou `history`. Avec `needs`, l'écran se cache dans une maison où aucun appareil ne donne cette valeur.

Chaque fois qu'une personne l'ouvre ou change un réglage, `Event::Visited` arrive avec l'écran, les réglages choisis, l'heure et le fuseau de la personne. Répondre dans les 10 secondes :

```rust
fn handle(&mut self, event: Event) {
    let Event::Visited(visit) = event else { return };
    let period = screens::chosen(&visit, "period");
    let page = describe(period);
    if let Err(refusal) = screens::answer(visit.id, &page) {
        log::warning(&format!("Écran refusé : {refusal:?}"));
    }
}
```

L'extension décrit, Genkano dessine. Une page contient des commandes (`Segments`, `Menu`, `Steps`, `Remove`) et des sections, avec du texte, un grand chiffre, des barres, un classement ou des courbes. Genkano choisit les couleurs, les échelles et la mise en page.

- Une commande change des réglages, et chaque réglage est un petit texte gardé dans l'adresse de la page. Ne rien garder dans l'extension : plusieurs personnes regardent peut-être le même écran.
- `settings` rend ce que l'extension a choisi elle-même, comme les premières courbes. L'interface le renvoie à la demande suivante, et l'écran ne change pas tout seul.
- `history::measures` rend les courbes d'un appareil, par tranches d'au moins 5 minutes, et `history::energy` ce que chaque appareil a consommé entre des dates.
- `clock::local` et `clock::day_start` donnent l'heure de la personne. `day_start` accepte un jour ou un mois qui déborde : le jour 0 est la veille du premier.
- `Language::of(&visit)` donne la langue de l'écran qui regarde, français ou anglais. Elle arrive comme un réglage nommé `language`, qui vaut `en` en anglais et manque en français : ne pas donner ce nom à un autre réglage. Une phrase s'écrit dans les deux langues au même endroit, comme `language.say("Durée", "Period")`.
- Tous les membres de la maison voient l'écran : ne pas y montrer un secret.

[`energy`](https://github.com/Genkano/genkano/tree/main/extensions/energy) et [`history`](https://github.com/Genkano/genkano/tree/main/extensions/history) sont des exemples complets.

## Apporter des appareils

Avec la permission `provide`, une extension relie des appareils que Genkano ne connaît pas. [`zigbee`](https://github.com/Genkano/genkano/tree/main/extensions/zigbee) est un exemple complet.

- `provider::offer` donne la liste complète des appareils, 2 000 au plus. Leur identifiant ne doit jamais changer : le plan et les automatisations le gardent. Genkano ajoute devant celui de l'extension.
- `provider::tell` annonce une valeur, un geste ou la présence d'un appareil.
- `Event::Ordered` apporte une commande. Répondre par `provider::sent` avec la valeur attendue, ou par `provider::failed`, dans les 10 secondes. Genkano attend ensuite cette valeur, et fait échouer la commande si elle n'arrive pas ou si l'extension tombe.

### Décrire ses propres réglages

Un appareil a souvent des réglages que Genkano ne connaît pas, comme une puissance d'aspiration ou un programme. L'extension les décrit, Genkano les montre sur la fiche de l'appareil, sans nouvelle version :

```rust
let choice = |value: &str, label: &str| Choice { value: value.into(), label: label.into(), confirm: None };
let suction = Control {
    id: "suction".into(),
    name: "Aspiration".into(),
    shape: Shape::Choice(vec![choice("quiet", "Douce"), choice("max", "Forte")]),
    confirm: None,
    group: None,
};
controls::offer(&[Panel { device: "1".into(), controls: vec![suction] }])
```

- `controls::offer` vient après `provider::offer`, et remplace tous les réglages. Un appareil en a 120 au plus.
- `Shape` vaut `Switch`, `Choice` (50 choix au plus), `Number` (des bornes, un pas, des décimales et une unité), `Button`, ou `Text` pour une information. Depuis l'interface 0.13, aussi `Entry`, un texte à écrire, et `Actions`, un élément d'une liste avec 4 gestes au plus.
- `group` range un réglage dans un onglet (0.13). Dès qu'il y en a un, la fiche de l'appareil garde les réglages sans onglet, et « Tous les réglages » ouvre les autres dans une fenêtre.
- `confirm` dit ce qui va se passer. L'écrire pour tout ce qui ouvre, efface ou ne se défait pas : la personne doit alors l'accepter.
- `controls::tell` annonce une valeur, même déjà connue.
- `Event::Adjusted` apporte un changement. Répondre dans les 10 secondes par `controls::failed`, ou par `controls::sent` avec les valeurs qui le confirment. Elles peuvent différer de celle demandée, et l'attente peut durer 10 minutes. Sans valeur à attendre, le changement est confirmé aussitôt.

Les automatisations n'utilisent pas ces réglages. L'allumage, la température ou le volume se disent donc avec `provider`. La fiche demande `"needs": "0.12"`. [`robot`](https://github.com/Genkano/genkano/tree/main/crates/extension/tests/robot) est un exemple complet.

Avec la permission `mqtt`, l'extension parle au courtier de la maison sans en connaître le mot de passe. `Event::Broker(true)` annonce qu'il est joint : c'est le moment d'appeler `mqtt::subscribe`, à chaque fois. Les messages arrivent dans `Event::Message`.

Avec la permission `matter`, elle parle au serveur Matter en JSON, sans en connaître l'adresse. `Event::Matter(true)` annonce qu'il est joint, ses messages arrivent dans `Event::MatterMessage`, et `matter::send` lui en envoie. Un message reçu fait 8 Mo au plus : lire celui d'une grande maison appareil par appareil, comme [`crates/matter`](https://github.com/Genkano/genkano/tree/main/crates/matter), pour tenir dans les 32 Mo.

Avec la permission `local`, elle parle en TLS aux appareils que l'administrateur ajoute, sans connaître leur adresse ni la clé montrée. `Event::Peers` donne leur liste, au démarrage puis à chaque changement. `peers::open` ouvre une connexion sur un des ports de la fiche, `Event::PeerOpened` apporte le certificat de l'appareil, `Event::PeerData` ses messages, et `peers::send` lui répond. L'hôte ne vérifie pas ce certificat, que ces appareils signent eux-mêmes : c'est à l'extension de retenir celui qu'elle a reconnu, comme [`crates/android-tv`](https://github.com/Genkano/extensions/tree/main/crates/android-tv). Sur un port de `clear`, il n'y a ni chiffrement ni certificat : ne rien y envoyer de secret. Avec `announced`, le port 0 (`local::ANNOUNCED`) désigne celui que l'appareil annonce. L'hôte ne le chiffre pas : c'est à l'extension de le faire, et de vérifier qui répond, comme [`crates/apple-tv`](https://github.com/Genkano/extensions/tree/main/crates/apple-tv). `peers::wake` réveille un appareil par l'adresse matérielle qu'il a donnée. Le plus simple est d'écrire un `Controller` ([`local.rs`](https://github.com/Genkano/genkano/blob/main/crates/link/src/local.rs)), sans réseau, et de le relier par `local::handle`.

Avec la permission `bluetooth`, elle lit et écrit les valeurs des appareils Bluetooth que l'administrateur ajoute. `Event::Peers` donne leur liste. `bluetooth::open` en joint un, et `Event::BluetoothOpened` apporte ce qu'il annonçait, ou `Event::BluetoothClosed` dit qu'il n'est pas joignable. `bluetooth::read` et `bluetooth::write` désignent une valeur par son identifiant complet, une demande à la fois par appareil : la réponse vient dans `Event::BluetoothAnswered`. Rouvrir après une coupure, en attendant un peu plus à chaque échec.

Avec la permission `account`, elle agit avec un compte en ligne, sans jamais voir son jeton. [`manifest.json` de `hilo`](https://github.com/Genkano/extensions/tree/main/extensions/hilo/manifest.json) est un exemple :

- `service` est le nom montré à la personne, `client` et `scope` viennent du service, et `authorize`, `token` et `redirect` sont des adresses complètes en `https`. L'application doit être publique, sans secret, et le service doit donner un jeton durable.
- La personne se connecte sur `authorize`, puis colle l'adresse de la page `redirect` où elle arrive.
- `api` liste les adresses de `network` qui reçoivent le jeton. L'hôte l'ajoute à chaque `network::fetch` et le renouvelle : ne pas écrire soi-même `Authorization`.
- `stream`, facultatif, est un serveur avec lequel garder une connexion ouverte, sous-domaines compris. Il ne reçoit pas le jeton, et peut aussi répondre à `network::fetch`.

Un service sans page de connexion prend `form` à la place de `authorize`, `token`, `client`, `scope` et `redirect`, comme dans [`wyze`](https://github.com/Genkano/extensions/tree/main/extensions/wyze) :

| Dans `form` | Effet |
| --- | --- |
| `fields` | Ce que la personne écrit, 6 champs au plus : `id`, `label`, `secret` pour le cacher, `md5` pour le résumer autant de fois avant l'envoi |
| `help` | La page du service où trouver une clé |
| `login`, `renew` | Les demandes `POST` en JSON qui donnent un jeton, puis le suivant : `url`, `headers`, `body`, et où lire `access` et `refresh` dans la réponse. `{{email}}` y est remplacé par le champ `email`, `{{refresh}}` par le jeton durable, `{{now}}` par l'heure en secondes |
| `lasts_s` | La durée d'un jeton, en secondes |
| `code_at` | Ce qui, dans la réponse, dit que le compte demande un second facteur |
| `refused` | Pour un service qui refuse un jeton sans répondre 401 : `{"at": "/code", "values": ["2001"]}` |
| `hmac_md5` | Un texte ajouté au jeton pour signer le corps d'une demande |

Genkano fait ces demandes lui-même, et ne garde que le jeton durable. Dans ses demandes vers les adresses `api`, l'extension écrit `{{access}}` là où va le jeton, dans un en-tête ou dans le corps, et `{{signature}}` dans l'en-tête qui porte la signature.

### Relier le compte soi-même

Quand le service demande autre chose, l'extension mène la connexion, avec `own` et sans `api`. [`tuya`](https://github.com/Genkano/extensions/tree/main/extensions/tuya) en est l'exemple :

```json
"account": {
  "service": "Exemple",
  "own": {
    "fields": [{ "id": "email", "label": "Courriel" }, { "id": "password", "label": "Mot de passe", "secret": true }],
    "scan": "Balaie ce code avec l'application."
  }
}
```

| Dans `own` | Effet |
| --- | --- |
| `fields` | Ce que la personne écrit d'abord, 6 champs au plus. `hint`, facultatif, dit où le trouver. Sans champ, la connexion commence aussitôt |
| `help` | Facultatif : la page du service qui aide à les remplir |
| `scan` | Facultatif : quoi faire du code QR, si l'extension en montre un |

1. `Event::Linking` apporte un numéro et les champs remplis. Répondre en moins de 30 secondes avec `account::step` : `Stage::Scan` montre un code QR, `Stage::Failed` dit pourquoi cela échoue, `Stage::Done` finit.
2. Garder la session avec `save` avant `Stage::Done` : l'extension redémarre aussitôt avec elle.
3. `Event::LinkingStopped` dit que la personne a renoncé.
4. Si le service ne veut plus du compte, `account::expired` le montre à la personne.

Genkano efface la mémoire de l'extension quand la personne oublie le compte. Un mot de passe ne se garde pas, et rien de tout cela ne va dans le journal.

Les appels passent par `network::fetch`, signés par l'extension. Pour un service qui parle autre chose que HTTP, `sockets::open` ouvre une connexion chiffrée, 2 au plus, vers une adresse `tls://nom:port` de `network`. Elle accepte un certificat à montrer et des autorités à ajouter, en DER. `genkano_link::mqtt` y parle MQTT.

### Suivre le compte

`account::state` dit si le compte manque, s'il est relié, ou si le service n'en veut plus. L'extension redémarre quand il change. Sans compte, offrir une liste vide. Avec un compte refusé, garder la liste et annoncer les appareils absents : la place qu'ils ont sur le plan ne bouge pas.

`network::connect` ouvre une WebSocket vers `stream` ou une adresse de `live`, 8 au plus, et rend un numéro. Ce qui en vient arrive dans `Event::Answered` sous ce numéro : le statut 101 quand elle est ouverte, 200 pour chaque message, une erreur quand elle est coupée. `network::send` y écrit, `network::close` la ferme. L'hôte ne la rouvre jamais de lui-même.

## Montrer une caméra en direct

Avec les permissions `live` et `provide`, `live::offer` dit, après `provider::offer`, lesquels de ses appareils sont des caméras. Quand une personne en regarde une, `Event::Watched` donne un numéro et l'appareil. L'extension répond en moins de 25 secondes par `live::ready`, avec les serveurs STUN et TURN à essayer, ou par `live::failed`, avec une raison à montrer. `Event::Signaled` apporte ensuite l'offre du navigateur et ses chemins, et `live::tell` lui donne ceux de la caméra. `Event::Unwatched` dit que la personne est partie.

L'extension traduit ces messages pour son service, par exemple sur une connexion de `network::connect`, permise vers les adresses de `live`. L'image va ensuite de la caméra au navigateur par WebRTC : ni l'extension ni Genkano ne la voient. [`wyze`](https://github.com/Genkano/extensions/tree/main/extensions/wyze) est un exemple.

## Exécuter les automatisations

Avec la permission `automation`, une extension remplace le moteur de Genkano, une fois `automation` arrêtée. Elle reprend les mêmes automatisations, écrites dans le même écran.

- `Event::Automation` apporte des nouvelles en JSON, dans l'ordre. La première, `home`, contient toute la maison : appareils, valeurs, scènes, automatisations et ce qu'elles avaient en cours. Elle revient si l'extension a pris trop de retard.
- `automation::tell` envoie une commande, garde ce qui est en cours, ou répond à une personne qui lit une trace ou fait un essai, dans les 10 secondes. 12 000 messages par minute, de 4 Mo au plus.
- `automation::wake_in_ms` demande un réveil précis.

[`pilot.rs`](https://github.com/Genkano/genkano/blob/main/crates/automation/src/pilot.rs) décrit tous les messages (`News` et `Wish`), et [`automation`](https://github.com/Genkano/genkano/tree/main/extensions/automation) est un exemple complet.

[`extension.wit`](https://github.com/Genkano/genkano/blob/main/crates/extension/wit/extension.wit) décrit toute l'interface. Les températures sont en dixièmes de degré.

## Signer

Seulement pour une extension donnée hors du magasin : le magasin compile la sienne, sans cette signature.

Une signature prouve que deux versions viennent du même auteur. Une fois une extension signée installée, Genkano refuse une mise à jour sans signature ou signée par une autre clé.

```sh
cargo install --git https://github.com/Genkano/genkano --tag v0.8.0 genkano-extension --bin sign-extension
sign-extension new-key auteur.key
sign-extension sign auteur.key mon-extension.wasm
```

`new-key` se lance une seule fois. Garder ce fichier secret, hors du dépôt, avec une copie : sans lui, les personnes doivent retirer l'extension pour installer la suite. Publier l'empreinte affichée permet à chacun de la comparer avec celle de l'écran `/extensions/`. La signature ne dit pas qui est l'auteur, ni si l'extension est honnête.

## Publier dans le magasin

Le magasin compile lui-même chaque extension depuis son code public. Ses règles et la marche à suivre sont dans [le dépôt du magasin](https://github.com/Genkano/store).

## Ce qu'il faut savoir

- `start` a 10 secondes, chaque évènement 2 secondes. Pour attendre, `wake_in` envoie `Event::Timer` plus tard. Un nouvel appel remplace le précédent.
- Une extension qui plante est relancée, et repart de `start`. `save` garde jusqu'à 64 Ko d'un démarrage à l'autre, `saved` les rend.
- Elle a 32 Mo de mémoire, 60 commandes et 60 demandes réseau par minute. Elle n'a ni fichiers ni accès direct au réseau.
- `network::fetch` rend un numéro, et la réponse arrive plus tard dans `Event::Answered`.
- `save` écrit aussitôt sur le disque dix fois de suite, puis une fois toutes les 10 secondes : ne garder que ce qui doit survivre à un redémarrage.
- Après un redémarrage, un appareil peut mettre un moment à annoncer ses valeurs : ne rien décider sans les connaître.
- L'interface ne fait que grandir. Une extension compilée depuis la 0.11 marche dans les versions suivantes de Genkano sans être compilée de nouveau : ce qu'elle ne connaît pas ne lui est pas envoyé.
- Une extension plus récente que la maison marche aussi si elle n'utilise rien de nouveau. Si elle utilise un cas ou une fonction ajoutés depuis, sa fiche le dit avec `"needs": "0.12"` : le magasin ne la propose alors qu'aux maisons qui les ont. Sans cela, Genkano la refuse à l'installation, ou l'arrête quand elle s'en sert.
