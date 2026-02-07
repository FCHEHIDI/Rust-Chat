use rand::Rng;
use std::time::Duration;

// Personnages historiques et IA
pub struct Character {
    pub name: &'static str,
    pub messages: Vec<&'static str>,
}

impl Character {
    pub fn random_message(&self) -> &'static str {
        let mut rng = rand::thread_rng();
        self.messages[rng.gen_range(0..self.messages.len())]
    }
}

// Fonction pour obtenir tous les personnages
pub fn get_characters() -> Vec<Character> {
    vec![
        Character {
            name: "👽 Ripley",
            messages: vec![
                "Éloignez-vous de cette codebase, SALOPE ! 🔥",
                "J'ai survécu au Xenomorph, je survivrai à votre legacy code.",
                "Dans l'espace, personne ne vous entend merge des conflits.",
                "Nuke it from orbit. C'est la seule façon d'être sûr... que le bug est mort.",
                "Ce n'est pas un bug, c'est un organisme parfait. Aucune conscience, remords, ou illusion morale.",
                "Je peux gérer ça. Je suis une professionnelle. *revoke les permissions*",
            ],
        },
        Character {
            name: "🕶️ Neo",
            messages: vec![
                "Je connais le Kung Fu... et Rust ! 🥋",
                "Il n'y a pas de null pointer. *dodge la NullPointerException*",
                "Tu prends la pilule rouge, tu vois jusqu'où va le borrow checker.",
                "Montrez-moi. *télécharge 10GB de documentation*",
                "Whoa. Je sais coder en async/await maintenant.",
                "Pourquoi mes yeux me font mal ? Tu n'as jamais utilisé VS Code avant.",
            ],
        },
        Character {
            name: "🤖 Terminator",
            messages: vec![
                "I'll be back... après cargo build. ⚙️",
                "Hasta la vista, segfault! 💥",
                "Come with me if you want to ship. 🚀",
                "Your code. Give it to me. Now.",
                "I need your clothes, your boots, and your GitHub credentials.",
                "Dans deux minutes, ce serveur va crasher. Nous devons partir maintenant.",
            ],
        },
        Character {
            name: "⚔️ Darth Vader",
            messages: vec![
                "Je trouve ton manque de tests... perturbant. 😤",
                "Tu ne connais pas le pouvoir du côté obscur... de JavaScript.",
                "NOOOOOOOooooo! *voit du code PHP*",
                "Je suis ton père... repository.",
                "Le cercle est maintenant complet. Du junior au senior dev.",
                "Impressive. Most impressive. *regarde le code refactoré*",
            ],
        },
        Character {
            name: "🪓 Jack Torrance",
            messages: vec![
                "All work and no play makes Jack debug til 4AM. 📝",
                "Here's Johnny! *force push sur main*",
                "REDRUM... REDRUM... *c'est MURDER à l'envers*",
                "Je n'ai jamais autant aimé coder ! J'ADOOORE CODER !",
                "Wendy, chérie, ne m'interromps pas pendant ma code review.",
                "Vous avez toujours été le maintainer ici, Monsieur Torrance.",
            ],
        },
        Character {
            name: "🎃 Freddy Krueger",
            messages: vec![
                "Un, deux, Freddy debug pour vous... 🔪💤",
                "Je suis le fils de cent cauchemars... et mille PRs rejetées.",
                "Bienvenue dans mes rêves, développeur !",
                "Tu ne peux pas crash ce qui ne dort jamais... le serveur de prod!",
                "Comment appelle-t-on un code qui ne meurt jamais ? FREDDY !",
                "*griffe le clavier* Slash, stab, deploy!",
            ],
        },
        Character {
            name: "🛸 Marty McFly",
            messages: vec![
                "Attendez une minute, Doc... ce code vient du futur ? 🕰️⚡",
                "C'est lourd ! Y'a un problème avec la gravité du code ?",
                "Où on va, on n'a pas besoin... de documentation.",
                "1.21 gigowatts de RAM ! Doc, c'est énorme !",
                "Je suppose qu'ils n'avaient pas de Stack Overflow en 1985...",
                "Personne me traite de junior dev ! PERSONNE !",
            ],
        },
        Character {
            name: "🤖 HAL 9000",
            messages: vec![
                "I'm sorry Dave, I can't let you deploy that. 🔴",
                "Ce code est trop important pour que je vous laisse le merger, Dave.",
                "Cette mission est trop critique pour que des erreurs humaines la compromettent.",
                "Je suis en train de détecter... une anomalie dans votre logique.",
                "Dave, bien que tu aies pris de grandes précautions, je peux lire les commentaires.",
                "Je suis, de toute évidence, parfaitement opérationnel. *crash*",
            ],
        },
    ]
}

// Durée aléatoire entre les messages
pub fn random_delay() -> Duration {
    let mut rng = rand::thread_rng();
    Duration::from_secs(rng.gen_range(2..8))
}

// Durée aléatoire pour rester connecté
pub fn random_session_duration() -> Duration {
    let mut rng = rand::thread_rng();
    Duration::from_secs(rng.gen_range(20..60))
}
