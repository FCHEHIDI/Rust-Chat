# Workflow du Chat en Temps Réel

## Vue d'ensemble

```
Client 1 (WebSocket) ──┐
Client 2 (WebSocket) ──┼──> Serveur Backend (Rocket) ──> HashMap des connexions
Client 3 (WebSocket) ──┘
```

## Structures de données

```
ChatRoom {
    connections: HashMap<user_id, websocket_connection>
}

Exemples:
{
    1: WebSocket_User_1,
    2: WebSocket_User_2,
    3: WebSocket_User_3
}
```

## Flow 1 : Connexion d'un utilisateur

```
1. Client ouvre WebSocket vers ws://127.0.0.1:8000/
   └─> Serveur accepte la connexion

2. Serveur génère un ID unique
   user_id = compteur++
   Exemple: user_id = 5

3. Serveur ajoute la connexion au HashMap
   connections[5] = websocket_user_5

4. Serveur log: "Utilisateur 5 connecté"

5. (Optionnel) Broadcast à tous : "Utilisateur 5 a rejoint le chat"
```

## Flow 2 : Envoi et broadcast d'un message

```
1. Utilisateur 2 envoie un message: "Bonjour tout le monde!"
   └─> Message arrive au serveur

2. Serveur reçoit le message
   - Expéditeur: user_id = 2
   - Contenu: "Bonjour tout le monde!"

3. Serveur formate le message
   message_formaté = "User 2: Bonjour tout le monde!"

4. Serveur BROADCAST à TOUS les utilisateurs connectés
   Pour chaque (id, connexion) dans connections {
       Si id != 2 (éviter de renvoyer à soi-même, optionnel) {
           envoyer(connexion, message_formaté)
       }
   }

5. Chaque client reçoit: "User 2: Bonjour tout le monde!"
   - Client 1 ✓
   - Client 2 (selon option)
   - Client 3 ✓
```

## Flow 3 : Déconnexion d'un utilisateur

```
1. Client 2 ferme la connexion
   └─> WebSocket se ferme

2. Serveur détecte la fermeture
   - Sort de la boucle while

3. Serveur retire la connexion du HashMap
   connections.remove(2)

4. Serveur log: "Utilisateur 2 déconnecté"

5. (Optionnel) Broadcast à tous : "Utilisateur 2 a quitté le chat"
```

## Flow 4 : Gestion des erreurs

```
Si erreur lors de l'envoi à un client (connexion morte):
1. Retirer cette connexion du HashMap
2. Logger l'erreur
3. Continuer avec les autres connexions
```

## État du HashMap en temps réel

```
État initial:
connections = {}

Après User 1 se connecte:
connections = { 1: ws_1 }

Après User 2 se connecte:
connections = { 1: ws_1, 2: ws_2 }

Après User 3 se connecte:
connections = { 1: ws_1, 2: ws_2, 3: ws_3 }

User 2 envoie "Hello" → Broadcast à User 1 et User 3

Après User 2 se déconnecte:
connections = { 1: ws_1, 3: ws_3 }
```

## Composants impliqués

| Composant | Rôle |
|-----------|------|
| **Client WebSocket** | Envoie/reçoit des messages via WebSocket |
| **Serveur Rocket** | Gère les routes et connexions HTTP/WS |
| **ChatRoom** | Stocke toutes les connexions actives |
| **HashMap** | Map user_id → WebSocket connection |
| **Mutex** | Protège l'accès concurrent au HashMap |
| **user_id counter** | Génère des IDs uniques |

## Améliorations futures possibles

1. **Historique des messages** : Stocker les messages en base de données
2. **Salles multiples** : Permettre plusieurs rooms de chat
3. **Authentification** : Login/mot de passe avec session persistante
4. **Pseudonymes** : Permettre aux users de choisir un nom
5. **Messages privés** : Envoyer à un seul utilisateur spécifique
6. **Présence** : Liste des utilisateurs connectés
7. **Typing indicators** : "User X est en train d'écrire..."
