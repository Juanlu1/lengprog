
-- Ej 5

--Son iguales porque en Haskell las funciones son "curried", osea que las funciones que toman varios argumentos, realmente toman de a 1 y devuelven una funcion que toma el siguiente argumento
--Primero se hace max 4, devuelve una funcion que acepta un int y devuelve otro int
--Despues se aplica esa funcion al 5

-- Ej 6
--Son funciones que toman una o mas funciones como argumentos y pueden devolver tambien una funcion
--Ejemplo: map, filter, fold
--Permiten modularizar y reutilizar codigo


-- Ej 7

--Verdadero, son funciones "curried". En haskell, todas las funciones son curried
--Viene de Haskell Curry (1900-1982) matematico

-- Ej 8
myMap :: (a -> b) -> [a] -> [b]
myMap _ [] = []
myMap f (x:xs) = f x : myMap f xs


main :: IO ()
main = do
  print $ myMap (*2) [1,2,3,4,5]
