father(terach, abraham).        male(terach).
father(abraham,isaac).          male(abraham).
father(abraham,ishmael).        male(isaac).
father(terach, nachor).         male(ishmael).
father(terach, haran).          male(nachor).
father(isaac, esau).            male(haran).
father(isaac, jacob).           male(esau).
father(haran, lot).             male(jacob).
father(haran, milcah).          male(lot).
father(haran, yiscah).
                                female(sarah).
mother(sarah, isaac).           female(hagar).
mother(hagar, ishmael).         female(milcah).
mother(rebecah, esau).          female(yiscah).
mother(rebecah, jacob).         female(rebecah).

% Ej 1

parent(X, Y) :- father(X, Y).
parent(X, Y) :- mother(X, Y).

grandparent(X, Y) :- parent(X, Z), parent(Z, Y).

sibling(X, Y) :- 
    parent(P, X), 
    parent(P, Y), 
    X \= Y.

grandoncle(X, Y) :- 
    grandparent(G, Y),
    sibling(X, G),
    male(X).

% Consulta para Jacob:
?- grandoncle(X, jacob).

% Ej 2

halfsibling(X, Y) :- 
    father(F, X), 
    father(F, Y),
    mother(M1, X), 
    mother(M2, Y),
    M1 \= M2,
    X \= Y.

halfsibling(X, Y) :- 
    mother(M, X), 
    mother(M, Y),
    father(F1, X), 
    father(F2, Y),
    F1 \= F2,
    X \= Y.

% Consulta para Isaac:
?- halfsibling(isaac, X).


% Ej 3
daughter(X, Y) :- 
    parent(Y, X), 
    female(X).

% Consulta para Haran:
?- daughter(X, haran).

% Ej 4

% Conjunto de reglas 1: SUBLISTA (elementos consecutivos)
sublista(L1, L2) :- prefijo(L1, L2).
sublista(L1, [_|T2]) :- sublista(L1, T2).

prefijo([], _).
prefijo([H|T1], [H|T2]) :- prefijo(T1, T2).

% Conjunto de reglas 2: SUBSECUENCIA (elementos en orden, no necesariamente consecutivos)
subsecuencia([], _).
subsecuencia([H|T1], [H|T2]) :- subsecuencia(T1, T2).
subsecuencia(L1, [_|T2]) :- subsecuencia(L1, T2).

% DIFERENCIA:
% sublista([3,4], [1,2,3,4,5]) -> TRUE (3 y 4 son consecutivos)
% sublista([3,5], [1,2,3,4,5]) -> FALSE (3 y 5 NO son consecutivos)
% subsecuencia([3,4], [1,2,3,4,5]) -> TRUE
% subsecuencia([3,5], [1,2,3,4,5]) -> TRUE (3 y 5 están en orden, aunque no consecutivos)