--Ej 9
collatz :: Integer -> [Integer]
collatz 1 = [1]
collatz n
  | even n    = n : collatz (n `div` 2)
  | otherwise = n : collatz (3 * n + 1)


numerosCollatz :: [Integer]
numerosCollatz = [n | n <- [1..100], length (collatz n) > 10]



--Ej 10

--Son equivalentes porque ambas aplican la función (+1) a cada elemento de la lista.
--La primera usa "secciones de operador": (+1) y la segunda usa una funcion lambda
--Prefiero (+1) porque es mas simple, se lee mas rapido y se entiende mas, es mas expresiva
--Usamos lambda cuando la funcion es mas compleja y no se puede expresar con secciones de operador

--Las secciones de operador son funciones abreviadas formadas a partir de operadores binarios (+, -, *)
--Se puede (+1) o (1+)



--Ej 11
myElem :: (Eq a) => a -> [a] -> Bool
myElem x = foldl (\acc y -> acc || y == x) False






-- 12. Redefinir suma usando foldl1
suma1 :: (Num a) => [a] -> a
suma1 = foldl1 (+)

--Se puede pero no maneja las listas vacias de la misma manera (tira error)


main :: IO ()
main = do
  print $ collatz 13
  
  print $ map (+1) [7, 3, 5, 1]
  print $ map (\x -> x + 1) [7, 3, 5, 1]
  
  print $ myElem 3 [1,2,3,4,5]
  print $ myElem 6 [1,2,3,4,5]
  
  print $ suma1 [1,2,3,4,5]
  print $ suma1 []