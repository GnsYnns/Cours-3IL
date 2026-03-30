import networkx as nx
import matplotlib.pyplot as plt
import random

def generer_graphe_excentrique(nb_sommets=15, nb_aretes_extra=30):
    """
    Génère un graphe connexe étiré pour favoriser de fortes excentricités.
    """
    # 1. Créer un chemin (Path Graph) pour garantir la connexité et un diamètre de base
    G = nx.path_graph(nb_sommets)
    
    # 2. Ajouter des arêtes supplémentaires de manière aléatoire pour dépasser 20
    # On tire des paires de sommets au hasard
    aretes_ajoutees = 0
    essais = 0
    max_essais = 1000 # Pour éviter une boucle infinie si le graphe est presque complet

    while aretes_ajoutees < nb_aretes_extra and essais < max_essais:
        u = random.randint(0, nb_sommets - 1)
        v = random.randint(0, nb_sommets - 1)
        
        # On n'ajoute pas d'auto-boucle et on vérifie si l'arête n'existe pas déjà
        if u != v and not G.has_edge(u, v):
            G.add_edge(u, v)
            aretes_ajoutees += 1
        essais += 1

    return G

# --- 1. Génération du graphe ---
nb_s = 10
# On veut > 20 arêtes. Le chemin de base en a 14. 14 + 7 = 21.
# On va en ajouter un peu plus pour le style.
graphe = generer_graphe_excentrique(nb_sommets=nb_s, nb_aretes_extra=10) 

# --- 2. Calcul des propriétés d'excentricité ---
# Attention: eccentricity() ne fonctionne que si le graphe est connexe.
if nx.is_connected(graphe):
    excentricites = nx.eccentricity(graphe)
    rayon = nx.radius(graphe)
    diametre = nx.diameter(graphe)
    centres = nx.center(graphe)
else:
    print("Erreur : Le graphe généré n'est pas connexe. Impossible de calculer les excentricités.")
    # Dans ce cas, on pourrait forcer la connexité, mais le path_graph le fait déjà.
    exit()

# --- 3. Affichage des résultats ---
print(f"--- Propriétés du Graphe ---")
print(f"Nombre de sommets : {graphe.number_of_nodes()}")
print(f"Nombre d'arêtes   : {graphe.number_of_edges()}")
print(f"Rayon du graphe   : {rayon}")
print(f"Diamètre du graphe: {diametre}")
print(f"Centres du graphe : {centres}")
print("\n--- Excentricités par sommet ---")
for sommet, ecc in sorted(excentricites.items()):
    annotation = " (CENTRE)" if sommet in centres else ""
    print(f"Sommet {sommet} : Excentricité = {ecc}{annotation}")

# --- 4. Visualisation ---
plt.figure(figsize=(12, 8))

# Calcul de la disposition (layout) - spring est bon pour voir la structure
pos = nx.spring_layout(graphe, seed=42) 

# Dessiner les sommets
nx.draw_networkx_nodes(graphe, pos, node_size=600, node_color='lightblue', edgecolors='black')

# Dessiner les arêtes
nx.draw_networkx_edges(graphe, pos, width=1.0, alpha=0.7)

# Dessiner les labels (numéros des sommets)
nx.draw_networkx_labels(graphe, pos, font_size=12, font_family='sans-serif')

plt.title(f"Graphe Excentrique ({nb_s} sommets, {graphe.number_of_edges()} arêtes)\nRayon={rayon}, Diamètre={diametre}")
plt.axis('off') # Cache les axes
plt.show()