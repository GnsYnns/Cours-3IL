# Réseaux TCP-IP

Cette matière couvre l’adressage IP, les équipements d’interconnexion, le routage et la configuration de réseaux avec Cisco IOS et Packet Tracer.

## Modèles et encapsulation

- Le modèle OSI sépare les fonctions réseau en couches ; TCP/IP les regroupe en une pile opérationnelle.
- À chaque couche correspondent un protocole, une unité de données et des équipements.
- L’encapsulation ajoute successivement en-têtes et informations de contrôle.
- Une adresse MAC identifie une interface sur le réseau local ; une adresse IP permet le routage entre réseaux.
- ARP associe une adresse IPv4 à une adresse MAC sur le réseau local.

## Adressage IPv4 et sous-réseaux

- Une adresse IPv4 contient une partie réseau et une partie hôte déterminées par le masque ou préfixe CIDR.
- Calculer adresse réseau, adresse de diffusion, plage d’hôtes et nombre d’adresses utilisables.
- Deux hôtes communiquent directement s’ils appartiennent au même sous-réseau.
- Sinon, ils envoient le paquet à leur passerelle par défaut.
- Le découpage en sous-réseaux limite les domaines de diffusion et organise le plan d’adressage.

## Commutateurs et routeurs

- Un commutateur apprend les adresses MAC et transmet les trames au bon port.
- Les VLAN segmentent logiquement un réseau commuté.
- Spanning Tree évite les boucles de niveau 2 tout en permettant une redondance physique.
- Un routeur relie plusieurs réseaux IP et choisit une route à partir de sa table de routage.
- Le routage peut être statique ou alimenté par un protocole dynamique.
- HSRP fournit une passerelle virtuelle redondante entre plusieurs routeurs.

## Services et mécanismes

- DHCP distribue automatiquement adresse, masque, passerelle et serveurs DNS.
- NAT traduit des adresses privées vers une ou plusieurs adresses publiques.
- WLAN applique les principes réseau aux liaisons sans fil avec des contraintes de couverture et de sécurité.
- ICMP permet notamment `ping` et participe au diagnostic des erreurs.

## Cisco IOS

- Modes utilisateur, privilégié, configuration globale et configuration d’interface.
- Commandes de diagnostic : `show running-config`, `show ip route`, `show arp`, `ping` et `traceroute`.
- Une interface doit recevoir adresse et masque puis être activée avec `no shutdown`.
- Enregistrer la configuration active afin qu’elle survive au redémarrage.
- Configurer et tester une liaison WAN entre routeurs.

## Méthode de diagnostic

1. Vérifier câblage et état des interfaces.
2. Contrôler adresse, masque et passerelle de chaque hôte.
3. Tester d’abord la pile locale, puis un voisin, la passerelle et enfin le réseau distant.
4. Examiner tables ARP, MAC et routage.
5. Utiliser le mode simulation de Packet Tracer pour suivre les trames et paquets.

## Points à maîtriser

- Réaliser rapidement les calculs de sous-réseaux.
- Expliquer à quel moment interviennent commutateur, routeur, ARP et passerelle.
- Prévoir le trajet aller et retour d’un paquet.
- Valider toute configuration avec des commandes d’observation, pas uniquement avec un ping final.
