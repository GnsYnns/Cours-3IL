import tkinter as tk
from tkinter import messagebox, simpledialog

from src.de_classique.lancer_6_faces import lancer_de
from src.de_personnalise.lancer_personnalise import lanceDePerso
from src.simulations.multi_lancers import lance_multiple

# from src.yahtzee.yahtzee_manager import jouer_partie_yahtzee


label_resultat = None
text_multi = None


def creer_fenetre_principale() -> tk.Tk:
    """Crée et configure la fenêtre principale Tkinter."""
    fenetre = tk.Tk()
    fenetre.title("Lancé de dés")
    fenetre.geometry("500x400")
    fenetre.resizable(False, False)
    return fenetre


def creer_widgets_menu(fenetre: tk.Tk) -> None:
    """Crée les boutons et zones d'affichage du menu principal."""
    global label_resultat, text_multi

    titre = tk.Label(
        fenetre, text="Menu principal - Lancement de dés", font=("Arial", 16)
    )
    titre.pack(pady=10)

    # Boutons d'actions
    frame_boutons = tk.Frame(fenetre)
    frame_boutons.pack(pady=10)

    bouton_6_faces = tk.Button(
        frame_boutons, text="Dé 6 faces", width=20, command=on_choisir_de_6_faces
    )
    bouton_6_faces.grid(row=0, column=0, padx=5, pady=5)

    bouton_personnalise = tk.Button(
        frame_boutons,
        text="Dé personnalisé",
        width=20,
        command=on_choisir_de_personnalise,
    )
    bouton_personnalise.grid(row=0, column=1, padx=5, pady=5)

    bouton_multi = tk.Button(
        frame_boutons,
        text="Lancers multiples",
        width=20,
        command=on_choisir_lancers_multiples,
    )
    bouton_multi.grid(row=1, column=0, padx=5, pady=5)

    bouton_yahtzee = tk.Button(
        frame_boutons, text="Yahtzee", width=20, command=on_choisir_yahtzee
    )
    bouton_yahtzee.grid(row=1, column=1, padx=5, pady=5)

    # Zone d'affichage du dernier résultat simple
    label_resultat = tk.Label(fenetre, text="Résultat : -", font=("Arial", 14))
    label_resultat.pack(pady=10)

    # Zone texte pour lancers multiples
    label_multi = tk.Label(fenetre, text="Résultats des lancers multiples :")
    label_multi.pack()

    text_multi = tk.Text(fenetre, height=8, width=50, state="disabled")
    text_multi.pack(pady=5)


def afficher_menu(fenetre: tk.Tk) -> None:
    """Affiche le menu principal (crée les widgets)."""
    creer_widgets_menu(fenetre)


def on_choisir_de_6_faces() -> None:
    """Action du bouton 'Dé 6 faces'."""
    global label_resultat
    valeur = lancer_de()  # fonction de l'élève 2
    if label_resultat is not None:
        label_resultat.config(text=f"Résultat (dé 6 faces) : {valeur}")


def on_choisir_de_personnalise() -> None:
    """Action du bouton 'Dé personnalisé'."""
    global label_resultat

    nb_faces = simpledialog.askinteger(
        "Dé personnalisé", "Nombre de faces du dé :", minvalue=2
    )
    if nb_faces is None:
        return  # utilisateur a annulé

    valeur = lanceDePerso(nb_faces)  # fonction de l'élève 3
    if label_resultat is not None:
        label_resultat.config(text=f"Résultat (dé {nb_faces} faces) : {valeur}")


def on_choisir_lancers_multiples() -> None:
    """Action du bouton 'Lancers multiples'."""
    global text_multi, label_resultat

    nb_lancers = simpledialog.askinteger(
        "Lancers multiples", "Combien de lancers ?", minvalue=1
    )
    if nb_lancers is None:
        return

    nb_faces = simpledialog.askinteger(
        "Lancers multiples", "Nombre de faces du dé :", minvalue=2
    )
    if nb_faces is None:
        return

    # fonction de l'élève 4, qui doit renvoyer une liste de résultats
    resultats = lance_multiple(nb_lancers, nb_faces)

    # affichage du dernier résultat dans le label
    if label_resultat is not None and resultats:
        label_resultat.config(
            text=f"Dernier lancer ({nb_faces} faces) : {resultats[-1]}"
        )

    # affichage de tous les résultats dans la zone de texte
    if text_multi is not None:
        text_multi.config(state="normal")
        text_multi.delete("1.0", tk.END)
        for i, valeur in enumerate(resultats, start=1):
            text_multi.insert(tk.END, f"Lancer {i} : {valeur}\n")
        text_multi.config(state="disabled")


def on_choisir_yahtzee() -> None:
    """Action du bouton 'Yahtzee'."""
    # La fonction de l'élève 5 peut par exemple renvoyer un texte de résumé,
    # ou gérer elle-même une autre fenêtre Tkinter.
    try:
        # message = jouer_partie_yahtzee()  # à définir par l'élève 5
        print("Hi")
    except TypeError:
        # Si l'élève 5 choisit une autre signature, vous adapterez ici.
        message = "La partie de Yahtzee a été lancée."

    messagebox.showinfo("Yahtzee", message)


def lancer_application() -> None:
    """Crée la fenêtre, affiche le menu et lance la boucle principale."""
    fenetre = creer_fenetre_principale()
    afficher_menu(fenetre)
    fenetre.mainloop()


# Optionnel : permettre de lancer directement ce fichier
if __name__ == "__main__":
    lancer_application()
