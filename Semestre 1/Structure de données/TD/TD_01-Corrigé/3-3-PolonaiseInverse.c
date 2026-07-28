#include "pile.h"
#include "file.h"

#include<stdio.h>
#include<stdlib.h>
#include<ctype.h>

typedef struct {
    char type; // n, p ou o
    union {
        int nombre;      // n
        char parenthese; // p
        char operateur;  // o
    };
} token;

file* parseInfix(char* entree) {
    file* sortie = creerFile();
    char c = entree[0];
    int i=0;
    while(c!='\0') {
        token* token = malloc(sizeof(token));
        if(isdigit(c)) {
            token->type = 'n';
            sscanf(entree+i, " %d", &(token->nombre));
            while(isdigit(entree[i+1])) {
                i++;
            }
        } else if(c == '(' || c == ')') {
            token->type = 'p';
            token->parenthese = c;
        } else {
            token->type = 'o';
            token->operateur = c;
        }
        enfiler(sortie, token);
        i++;
        c = entree[i];
    }
    return sortie;
}

void afficherExpression(file* expression) {
    token* token = malloc(sizeof(token));
    token->type = 'f'; // fin
    enfiler(expression, token);
    token = defiler(expression);
    while(token->type != 'f') {
        if(token->type == 'n') {
            printf("%d ", token->nombre);
        } else if(token->type == 'p') {
            printf("%c ", token->parenthese);
        } else {
            printf("%c ", token->operateur);
        }
        enfiler(expression, token);
        token = defiler(expression);
    }
    free(token);
    printf("\n");
}

char priorite(char op) {
    return op=='+'||op=='-'?1:2;
}

file* infix2postfix(file* entree) {
    file* sortie = creerFile();
    pile* pileOp = creerPile();
    token* tokenCourant;
    token* tokenPile;
    while((tokenCourant = defiler(entree)) != NULL) {
        if(tokenCourant->type == 'n') {
            enfiler(sortie, tokenCourant);
        } else if(tokenCourant->type == 'p' && tokenCourant->parenthese == '(') {
            empiler(pileOp, tokenCourant);
        } else if(tokenCourant->type == 'p') {
            while((tokenPile = depiler(pileOp)) != NULL && tokenPile->type != 'p') {
                enfiler(sortie, tokenPile);
            }
            free(tokenCourant);
            free(tokenPile);
        } else {
            while((tokenPile = depiler(pileOp)) != NULL && tokenPile->type == 'o' && priorite(tokenPile->operateur)>=priorite(tokenCourant->operateur)) {
                enfiler(sortie, tokenPile);
            }
            if(tokenPile != NULL) {
                empiler(pileOp, tokenPile);
            }
            empiler(pileOp, tokenCourant);
        }
    }
    while((tokenPile = depiler(pileOp)) != NULL) {
        enfiler(sortie, tokenPile);
    }
    supprimerPile(pileOp);
    return sortie;
}

int evaluerPostfix(file* expInfix) {
    pile* pile = creerPile();
    token* tokenCourant;
    token* operande1, * operande2;
    while((tokenCourant = defiler(expInfix)) != NULL) {
        if(tokenCourant->type == 'n') {
            empiler(pile, tokenCourant);
        } else {
            operande2 = depiler(pile);
            operande1 = depiler(pile);
            switch(tokenCourant->operateur) {
                case '+' : operande1->nombre += operande2->nombre; break;
                case '-' : operande1->nombre -= operande2->nombre; break;
                case '*' : operande1->nombre *= operande2->nombre; break;
                case '/' : operande1->nombre /= operande2->nombre; break;
                default : printf("opérateur inconnu...\n"); break;
            }
            free(tokenCourant);
            free(operande2);
            empiler(pile, operande1);
        }
    }
    operande1 = depiler(pile);
    supprimerPile(pile);
    return operande1->nombre;
}

int main(){
    char* expression = "14*((9+8)+(3*4+6*5)/7)+2";
    file* expInfix = parseInfix(expression);
    afficherExpression(expInfix);
    file* expPostfix = infix2postfix(expInfix);
    supprimerFile(expInfix);
    afficherExpression(expPostfix);
    int resultat = evaluerPostfix(expPostfix);
    supprimerFile(expPostfix);
    printf("Résultat : %d\n", resultat);
    return 0;
}