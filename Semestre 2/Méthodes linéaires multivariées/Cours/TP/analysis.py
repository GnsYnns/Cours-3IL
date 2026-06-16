#!/usr/bin/env python3
"""
TP5 : Test de Fisher et régression polynomiale
Analyse complète des 4 questions du TP
"""

import numpy as np
import math

# données
Temp = [23.8, 16.3, 27.2, 7.1, 25.1, 27.5, 19.4, 19.8, 32.2, 20.7]
O_3max = [115.4, 76.8, 113.8, 81.6, 115.4, 125, 83.6, 75.2, 136.8, 102.8]

def coeff_determination(y_estim, y):
    """Calcule le coefficient de détermination R²"""
    y_mean = np.mean(y)
    ss_tot = np.sum((y - y_mean)**2)
    ss_res = np.sum((y - y_estim)**2)
    r2 = 1 - (ss_res / ss_tot)
    return r2

def fisher_test(y_estim, y, k, n):
    """Test de Fisher pour comparer modèle vs modèle d'ordre 0"""
    y_mean = np.mean(y)
    ss_reg = np.sum((y_estim - y_mean)**2)
    ss_res = np.sum((y - y_estim)**2)
    df_reg = k - 1
    df_res = n - k
    ms_reg = ss_reg / df_reg
    ms_res = ss_res / df_res
    F = ms_reg / ms_res
    
    # Approximation de la p-value pour la loi F
    # Simplification : on utilise une approximation normale pour grands échantillons
    # Pour une implémentation complète, il faudrait scipy.stats.f
    return F, None  # Retourne None pour p-value (nécessite scipy)

def polynomial_regression(x, y, degree):
    """Effectue une régression polynomiale d'ordre 'degree'"""
    X = np.vander(x, degree+1, increasing=True)
    coeffs, residuals, rank, singular_values = np.linalg.lstsq(X, y, rcond=None)
    y_pred = X @ coeffs
    r2 = coeff_determination(y_pred, y)
    return coeffs, y_pred, r2

def main():
    x = np.array(Temp)
    y = np.array(O_3max)
    
    print("="*60)
    print("TP5 : TEST DE FISHER ET RÉGRESSION POLYNOMIALE")
    print("="*60)
    
    # Question 1: Modèle d'ordre 1
    print("\n" + "="*60)
    print("QUESTION 1: MODÈLE D'ORDRE 1")
    print("="*60)
    
    coeffs_1, y_pred_1, r2_1 = polynomial_regression(x, y, 1)
    
    print(f"Coefficients du modèle d'ordre 1:")
    print(f"a = {coeffs_1[1]:.6f}")
    print(f"b = {coeffs_1[0]:.6f}")
    print(f"Modèle: y = {coeffs_1[1]:.6f}x + {coeffs_1[0]:.6f}")
    print(f"Coefficient de détermination R² = {r2_1:.6f} ({r2_1*100:.2f}%)")
    
    if r2_1 > 0.7:
        print("✓ L'estimation semble correcte (R² > 0.7)")
    elif r2_1 > 0.5:
        print("⚠ L'estimation est moyenne (0.5 < R² < 0.7)")
    else:
        print("✗ L'estimation semble incorrecte (R² < 0.5)")
    
    F_1, _ = fisher_test(y_pred_1, y, 2, len(y))
    print(f"\nTest de Fisher (modèle d'ordre 1 vs ordre 0):")
    print(f"Statistique F = {F_1:.6f}")
    print("p-value = Nécessite scipy.stats.f pour le calcul exact")
    
    # Questions 2 & 3: Modèles d'ordre 2, 3 et 4
    print("\n" + "="*60)
    print("QUESTIONS 2 & 3: MODÈLES D'ORDRE 2, 3 ET 4")
    print("="*60)
    
    orders = [2, 3, 4]
    results = {}
    
    for order in orders:
        print(f"\n--- MODÈLE D'ORDRE {order} ---")
        
        coeffs, y_pred, r2 = polynomial_regression(x, y, order)
        results[order] = {'coeffs': coeffs, 'y_pred': y_pred, 'r2': r2}
        
        print(f"Coefficients du modèle d'ordre {order}:")
        equation = "y = "
        for i, coeff in enumerate(coeffs):
            if i == 0:
                equation += f"{coeff:.6f}"
            elif i == 1:
                equation += f" + {coeff:.6f}x"
            else:
                equation += f" + {coeff:.6f}x^{i}"
        print(equation)
        
        print(f"Coefficient de détermination R² = {r2:.6f} ({r2*100:.2f}%)")
        
        F, _ = fisher_test(y_pred, y, order+1, len(y))
        print(f"Test de Fisher: F = {F:.6f}")
        print("p-value = Nécessite scipy.stats.f pour le calcul exact")
    
    # Comparaison des modèles
    print("\n" + "="*60)
    print("COMPARAISON DES MODÈLES")
    print("="*60)
    
    print(f"Modèle ordre 1: R² = {r2_1:.6f}")
    for order in orders:
        print(f"Modèle ordre {order}: R² = {results[order]['r2']:.6f}")
    
    # Détermination du meilleur modèle
    best_order = 1
    best_r2 = r2_1
    
    for order in orders:
        if results[order]['r2'] > best_r2:
            best_r2 = results[order]['r2']
            best_order = order
    
    print(f"\n🏆 Le modèle le plus fidèle est le modèle d'ordre {best_order} avec R² = {best_r2:.6f}")
    
    # Question 4: Prolongement
    print("\n" + "="*60)
    print("QUESTION 4: PROLONGEMENT DES COURBES")
    print("="*60)
    
    print(f"Modèle sélectionné: ordre {best_order}")
    
    if best_order == 1:
        coeffs_best = coeffs_1
    else:
        coeffs_best = results[best_order]['coeffs']
    
    print(f"Coefficients du modèle:")
    equation = "y = "
    for i, coeff in enumerate(coeffs_best):
        if i == 0:
            equation += f"{coeff:.6f}"
        elif i == 1:
            equation += f" + {coeff:.6f}x"
        else:
            equation += f" + {coeff:.6f}x^{i}"
    print(equation)
    
    # Estimations pour les températures prolongées
    print(f"\nEstimations pour les températures prolongées:")
    x_min_extend = min(x) - 10
    x_max_extend = max(x) + 10
    
    for temp_ext in [x_min_extend, min(x)-5, max(x)+5, x_max_extend]:
        y_ext = 0
        for i, coeff in enumerate(coeffs_best):
            y_ext += coeff * (temp_ext ** i)
        print(f"T = {temp_ext:.1f}°C → O₃ max estimé = {y_ext:.2f}")
    
    print(f"\n⚠️  ATTENTION: Le prolongement comporte des risques:")
    print(f"   - Le modèle est validé uniquement sur l'intervalle [{min(x):.1f}, {max(x):.1f}]°C")
    print(f"   - Les estimations en dehors de cet intervalle sont moins fiables")
    print(f"   - Plus on s'éloigne des données mesurées, plus l'incertitude augmente")

if __name__ == "__main__":
    main()
