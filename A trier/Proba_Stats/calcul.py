import numpy as np
from scipy.stats import binom, poisson, norm
from math import sqrt

## ---------------------------------------------------
## 1. LOI BINOMIALE B(n, p)
## ---------------------------------------------------

# Contexte : Surveillance de 10 composants (n=10).
# La probabilité qu'un composant tombe en panne est p=0.05.
n_binom = 10
p_binom = 0.05

print(f"--- Loi Binomiale B(n={n_binom}, p={p_binom}) ---")

# a) Probabilité d'avoir EXACTEMENT k succès/pannes (P(X=k))
# Calculer la probabilité d'avoir exactement 2 pannes (k=2)
k_eq = 2
proba_eq = binom.pmf(k_eq, n_binom, p_binom)
print(f"P(X = {k_eq}) : {proba_eq:.4f}")

# b) Probabilité cumulée (P(X <= k))
# Calculer la probabilité d'avoir AU PLUS 1 panne (X <= 1)
k_le = 1
proba_le = binom.cdf(k_le, n_binom, p_binom)
print(f"P(X <= {k_le}) : {proba_le:.4f}")

# c) Probabilité d'avoir PLUS de k succès/pannes (P(X > k))
# Calculer la probabilité d'avoir PLUS de 2 pannes (X > 2)
k_gt = 2
proba_gt = 1 - binom.cdf(k_gt, n_binom, p_binom)
print(f"P(X > {k_gt}) : {proba_gt:.4f}")

# d) Paramètres théoriques
esperance_b = n_binom * p_binom
variance_b = n_binom * p_binom * (1 - p_binom)
print(f"Espérance E(X): {esperance_b}")
print(f"Écart-type σ(X): {sqrt(variance_b):.4f}")


## ---------------------------------------------------
## 2. LOI DE POISSON P(lambda)
## ---------------------------------------------------

# Contexte : Une usine a une moyenne de λ=3.5 défauts par jour.
lambda_poisson = 8.8

print(f"\n--- Loi de Poisson P(lambda={lambda_poisson}) ---")

# a) Probabilité d'avoir EXACTEMENT k occurrences (P(X=k))
# Calculer la probabilité d'avoir exactement 4 défauts (k=4)
k_eq = 2
proba_eq = poisson.pmf(k_eq, lambda_poisson)
print(f"P(X = {k_eq}) : {proba_eq:.4f}")

# b) Probabilité cumulée (P(X <= k))
# Calculer la probabilité d'avoir AU PLUS 2 défauts (X <= 2)
k_le = 2
proba_le = poisson.cdf(k_le, lambda_poisson)
print(f"P(X <= {k_le}) : {proba_le:.4f}")

# c) Paramètres théoriques
esperance_p = lambda_poisson
variance_p = lambda_poisson
print(f"Espérance E(X): {esperance_p}")
print(f"Écart-type σ(X): {sqrt(variance_p):.4f}")


## ---------------------------------------------------
## 3. LOI NORMALE N(mu, sigma)
## ---------------------------------------------------

# Contexte : La durée de vie d'un produit est N(mu=5000h, sigma=500h).
mu_norm = 5000  # Moyenne
sigma_norm = 500  # Écart-type

print(f"\n--- Loi Normale N(mu={mu_norm}, sigma={sigma_norm}) ---")

# a) Probabilité cumulée (P(X <= x))
# Calculer la probabilité que la durée de vie soit inf. à 4500h (P(X <= 4500))
x_le = 4500
proba_le = norm.cdf(x_le, mu_norm, sigma_norm)
print(f"P(X <= {x_le}h) : {proba_le:.4f}")

# b) Probabilité supérieure (P(X > x))
# Calculer la probabilité que la durée de vie soit sup. à 6000h (P(X > 6000))
x_gt = 6000
proba_gt = 1 - norm.cdf(x_gt, mu_norm, sigma_norm)
print(f"P(X > {x_gt}h) : {proba_gt:.4f}")

# c) Quantile (Trouver x tel que P(X <= x) = p)
# Trouver la durée de vie (x) correspondant au 90ème percentile (p=0.9)
# C'est-à-dire, 90% des produits vivent moins longtemps que x.
p_quantile = 0.90
quantile_x = norm.ppf(p_quantile, mu_norm, sigma_norm)
print(f"Quantile 90% : {quantile_x:.0f}h")
