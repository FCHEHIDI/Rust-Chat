# 🚀 RustCollab - Plan d'Action
*Plateforme de collaboration temps réel en Rust - MVP Professionnel*

## 🎯 Objectif
Créer un projet portfolio impressionnant pour Malt : une plateforme collaborative moderne (type Discord simplifié) démontrant expertise Rust + WebSocket + Full-stack.

---

## 🎨 Direction Artistique

### **Style UI : Steampunk Dark Gaming**
- **Palette** : Noirs profonds + Orange Rust + Cuivre/Bronze
- **Ambiance** : Cyberpunk industriel, néons subtils
- **Références** :
  - Cyberpunk 2077 UI
  - Valorant/Apex Legends menus
  - Discord dark mode
- **Éléments** : 
  - Particules mécaniques
  - Effets glassmorphism
  - Bordures métalliques
  - Typographie futuriste

---

## 📋 Scope du MVP (1-2 semaines)

### ✅ **Features INCLUSES**
1. **Authentification complète**
   - Register/Login (JWT)
   - Sessions persistantes
   - Logout

2. **Système de Serveurs**
   - Créer un serveur
   - Rejoindre un serveur (invite)
   - Lister ses serveurs
   - Quitter un serveur

3. **Channels par Serveur**
   - Créer channels textuels
   - Navigation entre channels
   - Channels publics/privés basique

4. **Chat Temps Réel**
   - WebSocket broadcast
   - Messages par channel
   - Historique persistant (DB)
   - Indicateur "typing..."

5. **Membres & Permissions**
   - Liste membres par serveur
   - Rôles : Admin / Membre
   - Permissions basiques (kick/ban)

6. **Interface Moderne**
   - Layout Discord-like
   - Sidebar serveurs
   - Sidebar channels
   - Zone chat principale
   - Responsive design

7. **Production Ready**
   - Déployé en ligne (Railway/Fly.io)
   - API REST documentée
   - README professionnel
   - Tests basiques

### ❌ **Features EXCLUES (pour l'instant)**
- Voice/Video
- Partage de fichiers/images
- Bots & webhooks
- Threads
- Recherche avancée
- Mobile app native
- GIFs/stickers

---

## 🗓️ Planning par Jour

### **Jour 1 : Restructuration & Database**
- [ ] Restructurer le projet (folders propres)
- [ ] Setup SQLite/PostgreSQL
- [ ] Créer models (User, Server, Channel, Message, Member)
- [ ] Migrations DB
- [ ] CRUD basique pour chaque model

### **Jour 2-3 : Backend Auth & API**
- [ ] Système Auth complet (JWT)
- [ ] Routes REST API :
  - `/auth/register`, `/auth/login`
  - `/servers` (CRUD)
  - `/channels` (CRUD)
  - `/messages` (list, send)
  - `/members` (list, add, remove)
- [ ] Middleware auth
- [ ] Tests endpoints principaux

### **Jour 4-5 : WebSocket Avancé**
- [ ] Rooms par channel (pas juste global)
- [ ] Join/Leave channels dynamique
- [ ] Broadcast ciblé par channel
- [ ] Typing indicators
- [ ] Présence utilisateurs (online/offline)

### **Jour 6-8 : Frontend React/Svelte**
- [ ] Setup Vite + React/Svelte + Tailwind
- [ ] Pages :
  - Login/Register
  - Dashboard serveurs
  - Vue serveur (channels + chat)
- [ ] Composants :
  - Sidebar serveurs
  - Sidebar channels
  - ChatWindow
  - MessageList
  - MessageInput
- [ ] WebSocket client intégré
- [ ] State management (Context/Zustand/Svelte stores)

### **Jour 9-10 : UI/UX Steampunk**
- [ ] Thème dark gaming complet
- [ ] Animations & transitions
- [ ] Particules/effets visuels
- [ ] Polish responsive
- [ ] Screenshots pour README

### **Jour 11-12 : Deploy & Documentation**
- [ ] Deploy backend (Railway/Fly.io)
- [ ] Deploy frontend (Vercel/Netlify)
- [ ] Setup CORS & env vars
- [ ] README professionnel avec :
  - Screenshots
  - Architecture diagram
  - Installation guide
  - API documentation
  - Live demo link
- [ ] Tests finaux end-to-end

### **Jour 13-14 : Buffer & Polish**
- [ ] Fix bugs
- [ ] Optimisations
- [ ] SEO & meta tags
- [ ] Vidéo démo courte (30-60s)
- [ ] Post LinkedIn

---

## 🏗️ Architecture Technique

### **Backend Stack**
```
Rust + Rocket
├── rocket_ws      → WebSocket
├── diesel/sqlx    → ORM Database
├── jsonwebtoken   → JWT Auth
├── bcrypt         → Hash passwords
└── serde          → JSON serialization
```

### **Frontend Stack**
```
React/Svelte + Vite
├── Tailwind CSS   → Styling
├── Zustand/Store  → State management
├── WebSocket API  → Temps réel
└── Axios/Fetch    → REST API
```

### **Database Schema (SQLite/PostgreSQL)**
```sql
users
  - id (PK)
  - username (unique)
  - email (unique)
  - password_hash
  - created_at

servers
  - id (PK)
  - name
  - owner_id (FK → users)
  - created_at

channels
  - id (PK)
  - server_id (FK → servers)
  - name
  - created_at

messages
  - id (PK)
  - channel_id (FK → channels)
  - user_id (FK → users)
  - content
  - created_at

members
  - id (PK)
  - server_id (FK → servers)
  - user_id (FK → users)
  - role (admin/member)
  - joined_at
```

---

## 📊 Métriques de Succès

### **Pour Malt/Portfolio**
- ✅ Projet **déployé** et accessible en ligne
- ✅ Code **propre** et bien structuré
- ✅ **Documentation** complète (README, API)
- ✅ **Screenshots/Vidéo** de qualité
- ✅ Démonstration des **compétences clés** :
  - Rust backend
  - WebSocket temps réel
  - Auth & sécurité
  - Database design
  - Frontend moderne
  - DevOps (deploy)

### **Fonctionnel**
- 🎯 Auth fonctionne (login/register/logout)
- 🎯 Créer/rejoindre serveurs
- 🎯 Créer channels
- 🎯 Chat temps réel opérationnel
- 🎯 Messages persistants
- 🎯 UI responsive et agréable

---

## 💡 Notes & Idées

### **Quick Wins (si on a du temps)**
- Easter eggs dans les messages (commandes /giphy, /meme)
- Dark/Light theme toggle
- Notifications desktop
- Markdown support messages
- Code syntax highlighting

### **Tech à explorer**
- **Spline.design** pour mascotte 3D no-code
- **Framer Motion** pour animations React
- **react-spring** pour physics animations
- **Lottie** pour animations vectorielles

### **Optimisations futures**
- Redis pour cache sessions
- PostgreSQL en production
- Rate limiting
- Compression WebSocket
- CDN pour assets

---

## 🎬 Démo & Communication

### **Vidéo Démo (30-60s)**
1. Ouverture : logo + titre projet
2. Register/Login rapide
3. Créer un serveur
4. Créer des channels
5. Chatter en temps réel (multi-fenêtres)
6. Montrer les bots automatiques
7. Showcase UI/animations
8. Call to action (GitHub link)

### **Post LinkedIn**
```
🚀 RustCollab : Plateforme collaborative temps réel en Rust

Fier de partager mon dernier projet : une plateforme de 
collaboration moderne construite from scratch avec Rust.

✨ Features :
• WebSocket temps réel
• Auth JWT sécurisée  
• Architecture scalable
• UI moderne Steampunk

🛠️ Stack : Rust, Rocket, WebSocket, React, Tailwind

[Lien démo] | [GitHub]

#Rust #WebSocket #FullStack #RealTime #Dev
```

---

## 🔗 Ressources Utiles

### **Inspiration UI**
- https://dribbble.com/search/discord-ui
- https://www.behance.net/search/projects/?search=gaming%20chat
- https://www.awwwards.com/ (dark themes)

### **Templates Steampunk**
- Tailwind UI components
- shadcn/ui dark theme
- DaisyUI gaming theme

### **Documentation**
- Rocket.rs docs
- Diesel/SQLx guides
- JWT best practices
- WebSocket patterns

---

## ✅ Checklist Finale (avant push LinkedIn)

- [ ] Code clean & commenté
- [ ] Tests passent
- [ ] README impeccable (screenshots, installation, demo link)
- [ ] Déployé en production (backend + frontend)
- [ ] Vidéo démo montée
- [ ] Post LinkedIn rédigé
- [ ] GitHub repo public avec description
- [ ] Tags GitHub corrects (rust, websocket, real-time, etc.)

---

**Date de début** : 8 février 2026  
**Deadline objectif** : 22 février 2026 (2 semaines)  
**Status** : 🟢 Ready to start

*Let's build something impressive! 🚀*
