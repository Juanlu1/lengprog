{-# OPTIONS_GHC -Wno-unrecognised-pragmas #-}
{-# HLINT ignore "Redundant bracket" #-}
import Data.List (nub, intersect, (\\))
import Data.Char (digitToInt, isDigit, toUpper)

-- Ej 1
union :: Eq a => [a] -> [a] -> [a]
-- union first ++ second
-- union first second = nub (first ++ second) -- nub elimina duplicados
union first second = first ++ [y | y <- second, y `notElem` first] -- es una list comprehension


-- Ej 2
interseccion :: Eq a => [a] -> [a] -> [a]
interseccion first second = [x | x <- first, x `elem` second]


-- Ej 3
diferencia :: Eq a => [a] -> [a] -> [a]
diferencia first second = [x | x <- first, x `notElem` second]


-- Ej 4
diferenciaSimetrica :: Eq a => [a] -> [a] -> [a]
diferenciaSimetrica first second = (diferencia first second) `union` (diferencia second first)

main :: IO ()
main = do
  print $ union [1,2,3] [3,4,5]
  print $ interseccion [1,2,3] [2,3,4]
  print $ diferencia [1,2,3] [2,3,4]
  print $ diferenciaSimetrica [1,2,3] [3,4,5]
