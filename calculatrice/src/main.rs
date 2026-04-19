// ============================================================
// CALCULATRICE EN RUST - Code commente pour l'apprentissage
// ============================================================

// `use` = importer des elements d'un module (comme `import` en Python/JS)
// `std` = la bibliotheque standard de Rust (fournie avec le langage)
// `std::io` = le module d'entree/sortie (Input/Output)
//
// `io::self` -> on importe le module `io` lui-meme pour pouvoir ecrire `io::stdin()`
//               au lieu de `std::io::stdin()` (plus court)
// `Write`    -> un "trait" (= une interface/capacite) qui donne la methode `.flush()`
//               on en a besoin pour forcer l'affichage du prompt `> ` avant la saisie
use std::io::{self, Write};

// `fn main()` = le point d'entree du programme. Rust execute toujours `main()` en premier.
fn main() {
    // `println!` = macro (le ! indique que c'est une macro, pas une fonction classique)
    // Une macro genere du code a la compilation. println! gere le formatage automatiquement.
    println!("Bienvenue dans la calculatrice Rust !");

    // --- DECLARATION DE L'HISTORIQUE ---
    // `let` = declarer une variable
    // `mut` = "mutable" -> on pourra modifier cette variable plus tard (par defaut en Rust,
    //          les variables sont IMMUTABLES, on ne peut pas les changer)
    //
    // `Vec<String>` = un vecteur (liste dynamique) qui contient des String
    //   - Vec = comme un ArrayList en Java ou une list en Python
    //   - String = texte possede (owned), stocke sur le heap (tas memoire)
    //
    // `Vec::new()` = appel de la fonction associee `new` sur le type `Vec`
    //   `::` signifie ici "fonction associee au type" (comme une methode statique en Java/C#)
    //   C'est different de `.` qui appelle une methode sur une INSTANCE
    //   Exemples de `::` : Vec::new(), String::new(), String::from("hello")
    //   Exemples de `.`  : historique.push(...), input.trim()
    let mut historique: Vec<String> = Vec::new();

    // `loop` = boucle infinie. Elle tourne jusqu'a ce qu'on fasse `break`
    // C'est different de `while` ou `for` : ici on ne sait pas quand l'utilisateur veut quitter
    loop {
        // `print!` (sans ln) = affiche SANS retour a la ligne
        // On veut que le curseur reste sur la meme ligne apres `> `
        print!("> ");

        // Le terminal garde le texte en memoire tampon (buffer) avant de l'afficher.
        // `flush()` force l'affichage immediat du `> ` AVANT que l'utilisateur tape.
        //
        // `io::stdout()` = recupere la sortie standard (l'ecran/terminal)
        // `.flush()`     = vide le buffer -> affiche maintenant
        // `.unwrap()`    = "si ca echoue, plante le programme"
        //   -> flush() retourne un Result (Ok ou Err). unwrap() extrait le Ok,
        //      et panique (crash) si c'est un Err. Acceptable ici car un echec
        //      d'ecriture sur stdout est un probleme grave et rare.
        io::stdout().flush().unwrap();

        // --- LECTURE DE L'ENTREE UTILISATEUR ---
        // `String::new()` = cree une String vide (texte de taille 0)
        // `mut` car read_line() va MODIFIER cette variable en y ajoutant le texte tape
        let mut input = String::new();

        // `io::stdin()` = recupere l'entree standard (le clavier)
        // `.read_line(&mut input)` = lit une ligne et la stocke dans `input`
        //
        // `&mut input` -> on passe une REFERENCE MUTABLE a input
        //   `&`   = reference (on prete la variable sans la donner)
        //   `mut` = la fonction a le droit de MODIFIER la variable pretee
        //   C'est le systeme d'OWNERSHIP de Rust :
        //     - Chaque valeur a un seul proprietaire
        //     - On peut preter via des references (&)
        //     - Pour modifier via un pret, il faut &mut
        //
        // `.expect("...")` = comme unwrap(), mais avec un message d'erreur personnalise
        //   Si read_line echoue -> le programme plante avec ce message
        io::stdin().read_line(&mut input).expect("Erreur de lecture");

        // `.trim()` = enleve les espaces et le '\n' (retour a la ligne) au debut et a la fin
        //
        // `let input = input.trim()` -> on "masque" (shadow) l'ancienne variable `input`
        //   Le SHADOWING permet de reutiliser le meme nom avec un nouveau type/valeur
        //   Ici : l'ancien `input` etait un `String`, le nouveau est un `&str` (slice de texte)
        //   `&str` = une reference vers du texte, plus leger qu'un String
        let input = input.trim();

        // --- COMMANDES SPECIALES ---
        // `==` compare le contenu du texte (pas l'adresse memoire)
        // `break` = sort de la boucle `loop`
        if input == "quit" {
            break;
        }

        if input == "history" {
            println!("--- Historique ---");
            // `for h in &historique` = itere sur des REFERENCES vers chaque element
            //   `&historique` -> on emprunte le vecteur, on ne le consomme pas
            //   Si on ecrivait `for h in historique` (sans &), le vecteur serait CONSOMME
            //   (= deplace/move) et on ne pourrait plus l'utiliser apres !
            for h in &historique {
                // `{}` = placeholder, remplace par la valeur de `h`
                println!("{}", h);
            }
            // `continue` = saute le reste de la boucle et recommence au debut
            continue;
        }

        // --- PARSING DE L'ENTREE ---
        // `let parts: Vec<&str>` = on declare le type explicitement
        //   `Vec<&str>` = vecteur de slices de texte (references vers des morceaux de `input`)
        //
        // `input.split_whitespace()` = decoupe le texte par les espaces -> iterateur
        // `.collect()` = transforme l'iterateur en collection (ici un Vec)
        //   Rust a besoin du type (Vec<&str>) pour savoir QUOI collecter
        let parts: Vec<&str> = input.split_whitespace().collect();

        // `.len()` = nombre d'elements dans le vecteur
        if parts.len() != 3 {
            println!("Erreur : Format invalide (ex: 5 + 10)");
            continue;
        }

        // --- CONVERSION DES NOMBRES ---
        // `parts[0]` = premier element du vecteur (les indices commencent a 0)
        // `.parse()` = convertit du texte en nombre
        //   Retourne un `Result<f64, ParseError>` car la conversion peut echouer
        //
        // `f64` = nombre a virgule flottante sur 64 bits (comme `double` en C/Java)
        //
        // `match` = pattern matching, comme un switch surpuissant
        //   On est OBLIGE de gerer tous les cas (exhaustivite) -> pas d'oubli possible !
        //   `Ok(n)`  = la conversion a reussi, `n` contient le nombre
        //   `Err(_)` = la conversion a echoue, `_` = on ignore le detail de l'erreur
        let num1: f64 = match parts[0].parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Nombre invalide : {}", parts[0]);
                continue;
            }
        };

        // `parts[1]` = l'operateur ("+", "-", "*", "/")
        // C'est un `&str` (slice de texte), pas besoin de le convertir
        let operator = parts[1];

        let num2: f64 = match parts[2].parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Nombre invalide : {}", parts[2]);
                continue;
            }
        };

        // --- CALCUL ---
        // `match operator` = on compare l'operateur a chaque motif
        //
        // Le resultat est de type `Result<f64, &str>` :
        //   `Ok(valeur)`  = le calcul a reussi
        //   `Err(message)` = erreur (division par zero, operateur inconnu)
        //
        // `Result` est un ENUM (enumeration) avec 2 variantes : Ok et Err
        //   C'est la maniere de Rust de gerer les erreurs SANS exceptions
        //
        // `_` dans le match = "tout le reste" (cas par defaut, comme default en switch)
        let resultat = match operator {
            "+" => Ok(num1 + num2),
            "-" => Ok(num1 - num2),
            "*" => Ok(num1 * num2),
            "/" => {
                if num2 == 0.0 {
                    Err("Division par zero !")
                } else {
                    Ok(num1 / num2)
                }
            }
            _ => Err("Operateur inconnu (utilisez + - * /)"),
        };

        // --- AFFICHAGE DU RESULTAT ---
        // On utilise encore `match` pour gerer le Result
        match resultat {
            Ok(res) => {
                println!("= {}", res);
                // `format!` = comme println! mais retourne un String au lieu d'afficher
                // On cree la ligne d'historique : "5 + 3 = 8"
                let entree_historique = format!("{} {} {} = {}", num1, operator, num2, res);
                // `.push()` = ajoute un element a la fin du Vec (comme append en Python)
                historique.push(entree_historique);
            }
            Err(e) => println!("Erreur : {}", e),
        }
    } // Fin de la boucle `loop`

    println!("Merci d'avoir utilise la calculatrice. A bientot !");
}
