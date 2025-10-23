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

% EJ 5
norepetitions([], []).
norepetitions([H|T], L2) :- % H seria 1, T seria [2,3]
    member(H, T),  % Si H aparece más adelante en T
    norepetitions(T, L2).  % No lo incluimos ahora
norepetitions([H|T], [H|L2]) :- 
    \+ member(H, T),  % Si H NO aparece más adelante
    norepetitions(T, L2).  % Lo incluimos

% Consulta ejemplo:
?- norepetitions([5,3,7,1,3,5,7], L2).
% Resultado: L2 = [1,3,5,7]

% Ej 6
replace(_, _, [], []).
replace(X, Y, [X|T1], [Y|T2]) :- % Si el primer elemento es X, lo reemplazamos por Y
    replace(X, Y, T1, T2).
replace(X, Y, [H|T1], [H|T2]) :- % Si el primer elemento no es X, lo dejamos igual
    X \= H,
    replace(X, Y, T1, T2).

% Ejemplo:
?- replace(3, 99, [1,3,2,3,4], L2).
% Resultado: L2 = [1,99,2,99,4]

% Ej 7
edge(a, b).
edge(b, c).
edge(b, d).
edge(b, e).
edge(d, f).
edge(e, f).

% Versión simple (sin manejo de ciclos)
reachable_simple(X, Y) :- edge(X, Y).
reachable_simple(X, Y) :- edge(X, Z), reachable_simple(Z, Y).

% Versión con manejo de ciclos (usando lista de visitados)
reachable(X, Y) :- reachable(X, Y, [X]).

reachable(X, Y, _) :- edge(X, Y).
reachable(X, Y, Visited) :- 
    edge(X, Z),
    \+ member(Z, Visited),  % No visitar nodos ya visitados
    reachable(Z, Y, [Z|Visited]).

% Ej 8
% Si agregamos edge(b, a) después de edge(a, b), creamos un ciclo: a->b->a
% El predicado reachable_simple entraría en recursión infinita.
% Solución: usar una lista de nodos visitados (como en reachable/1 arriba)