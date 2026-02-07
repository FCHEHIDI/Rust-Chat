use std::sync::atomic::{AtomicUsize, Ordering};
use std::collections::HashMap;
use rocket::{State, tokio::sync::Mutex};
use rocket::tokio::sync::mpsc;
use rocket::serde::json::Json;
use serde::{Serialize, Deserialize};

use rocket::futures::{StreamExt, SinkExt};
use rocket_ws::{WebSocket, Channel, Message};

mod bot;

// Compteur global pour attribuer des IDs uniques aux utilisateurs
static USER_ID_COUNTER: AtomicUsize = AtomicUsize::new(1);

// Structure pour un message de chat
#[derive(Serialize, Deserialize, Clone, Debug)]
struct ChatMessage {
    username: String,
    message: String,
}

// Structure pour les stats
#[derive(Serialize)]
struct ChatStats {
    connected_users: usize,
    total_connections: usize,
}

// Structure pour représenter une salle de chat
struct ChatRoom {
    connections: Mutex<HashMap<usize, mpsc::UnboundedSender<Message>>>,
    usernames: Mutex<HashMap<usize, String>>,
}

// Implémentation de la salle de chat
impl ChatRoom {
    fn new() -> Self {
        ChatRoom {
            connections: Mutex::new(HashMap::new()),
            usernames: Mutex::new(HashMap::new()),
        }
    }
    
    async fn broadcast(&self, message: ChatMessage, exclude_id: Option<usize>) {
        let json_msg = serde_json::to_string(&message).unwrap();
        let connections = self.connections.lock().await;
        
        for (&id, tx) in connections.iter() {
            if Some(id) != exclude_id {
                let _ = tx.send(Message::Text(json_msg.clone()));
            }
        }
    }
}

// Endpoint pour les statistiques
#[rocket::get("/stats")]
async fn stats(state: &State<ChatRoom>) -> Json<ChatStats> {
    let connections = state.connections.lock().await;
    Json(ChatStats {
        connected_users: connections.len(),
        total_connections: USER_ID_COUNTER.load(Ordering::Relaxed) - 1,
    })
}

#[rocket::get("/")]
// Route pour gérer les connexions WebSocket
fn chat<'r>(ws: WebSocket, state: &'r State<ChatRoom>) -> Channel<'r> {
    ws.channel(move |stream| Box::pin(async move {
        println!("Nouvelle connexion WebSocket établie !");

        // Attribuer un ID unique à l'utilisateur
        let user_id = USER_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
        let username = format!("User{}", user_id);
        println!("Utilisateur {} connecté", username);

        // Séparer le flux en sink (pour envoyer des messages) 
        // et stream (pour recevoir des messages)
        let (mut ws_sink, mut ws_stream) = stream.split();
        
        // Créer un channel pour cette connexion
        let (tx, mut rx) = mpsc::unbounded_channel();
        
        // Ajouter le sender à la liste des connexions et le username
        {
            let mut connections = state.connections.lock().await;
            let mut usernames = state.usernames.lock().await;
            connections.insert(user_id, tx);
            usernames.insert(user_id, username.clone());
        }

        // Envoyer un message de bienvenue
        let welcome_msg = ChatMessage {
            username: "🤖 Système".to_string(),
            message: format!("{} a rejoint le chat !", username),
        };
        state.broadcast(welcome_msg, None).await;

        // Task pour envoyer les messages du channel vers le WebSocket
        let send_task = rocket::tokio::spawn(async move {
            while let Some(msg) = rx.recv().await {
                if ws_sink.send(msg).await.is_err() {
                    break;
                }
            }
        });

        // Boucle pour recevoir les messages du client
        while let Some(message) = ws_stream.next().await {
            match message {
                Ok(msg) => {
                    if let Ok(text) = msg.to_text() {
                        println!("{} envoie: {}", username, text);
                        
                        // Parser le message (peut être JSON ou texte simple)
                        let chat_msg = if let Ok(parsed) = serde_json::from_str::<ChatMessage>(text) {
                            parsed
                        } else {
                            ChatMessage {
                                username: username.clone(),
                                message: text.to_string(),
                            }
                        };
                        
                        // Broadcaster le message à tous les utilisateurs
                        state.broadcast(chat_msg, Some(user_id)).await;
                    }
                }
                Err(e) => {
                    println!("Erreur de réception: {}", e);
                    break;
                }
            }
        }
        
        // Cleanup
        send_task.abort();
        {
            let mut connections = state.connections.lock().await;
            let mut usernames = state.usernames.lock().await;
            connections.remove(&user_id);
            usernames.remove(&user_id);
        }
        
        // Message de déconnexion
        let goodbye_msg = ChatMessage {
            username: "🤖 Système".to_string(),
            message: format!("{} a quitté le chat.", username),
        };
        state.broadcast(goodbye_msg, None).await;
        
        println!("Utilisateur {} déconnecté", username);

        Ok(())
    }))
}

// Fonction pour spawn des bots
async fn spawn_bots() {
    use tokio_tungstenite::{connect_async, tungstenite::Message as WsMessage};
    use rocket::futures::stream::StreamExt;
    use rocket::futures::sink::SinkExt;
    
    rocket::tokio::spawn(async move {
        // Attendre que le serveur démarre
        rocket::tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        
        let characters = bot::get_characters();
        
        // Spawn un bot pour chaque personnage
        for character in characters {
            let char_name = character.name.to_string();
            rocket::tokio::spawn(async move {
                loop {
                    // Se connecter
                    match connect_async("ws://127.0.0.1:8000/").await {
                        Ok((ws_stream, _)) => {
                            println!("🤖 {} s'est connecté !", char_name);
                            let (mut write, _read) = ws_stream.split();
                            
                            // Durée de la session
                            let session_duration = bot::random_session_duration();
                            let session_start = std::time::Instant::now();
                            
                            // Envoyer des messages périodiquement
                            loop {
                                if session_start.elapsed() > session_duration {
                                    println!("🤖 {} se déconnecte (fin de session)", char_name);
                                    break;
                                }
                                
                                rocket::tokio::time::sleep(bot::random_delay()).await;
                                
                                let msg = character.random_message();
                                let chat_msg = ChatMessage {
                                    username: char_name.clone(),
                                    message: msg.to_string(),
                                };
                                
                                let json = serde_json::to_string(&chat_msg).unwrap();
                                if write.send(WsMessage::Text(json)).await.is_err() {
                                    break;
                                }
                            }
                            
                            // Se déconnecter
                            let _ = write.close().await;
                        }
                        Err(e) => {
                            println!("❌ {} ne peut pas se connecter: {}", char_name, e);
                        }
                    }
                    
                    // Attendre avant de se reconnecter
                    rocket::tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                }
            });
            
            // Délai entre chaque spawn de bot
            rocket::tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }
    });
}

#[rocket::main]
async fn main() {
    // Spawn les bots en arrière-plan
    spawn_bots().await;
    
    let _ = rocket::build()
    .mount("/", rocket::routes![chat, stats])
    .manage(ChatRoom::new())
    .launch()
    .await;
}
