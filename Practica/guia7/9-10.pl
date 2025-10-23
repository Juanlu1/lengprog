% Ej 9
istree(nil).
istree(bintree(_, Left, Right)) :- 
    istree(Left), 
    istree(Right).

% Ejemplos:
% ?- istree(nil).  -> true
% ?- istree(bintree(5, nil, nil)).  -> true
% ?- istree(bintree(5, bintree(3, nil, nil), nil)).  -> true
% ?- istree(bintree(5, invalid, nil)).  -> false

% Ej 10
searchtree(X, bintree(X, _, _)).  % X está en la raíz
searchtree(X, bintree(_, Left, _)) :- searchtree(X, Left).  % Buscar en subárbol izquierdo
searchtree(X, bintree(_, _, Right)) :- searchtree(X, Right).  % Buscar en subárbol derecho

% Ejemplo:
% Árbol: bintree(5, bintree(3, nil, nil), bintree(7, nil, nil))
% ?- searchtree(3, bintree(5, bintree(3, nil, nil), bintree(7, nil, nil))).
% Resultado: true
% ?- searchtree(10, bintree(5, bintree(3, nil, nil), bintree(7, nil, nil))).
% Resultado: false