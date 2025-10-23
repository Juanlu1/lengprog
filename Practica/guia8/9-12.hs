{-# OPTIONS_GHC -Wno-unrecognised-pragmas #-}
{-# HLINT ignore "Use foldr" #-}

import Data.List (nub, intersect, (\\))
import Data.Char (digitToInt, isDigit, toUpper)

-- Ej 9
insertarOrdenado :: Ord a => a -> [a] -> [a]
insertarOrdenado x [] = [x]
insertarOrdenado x (y:ys)
  | x <= y    = x : y : ys
  | otherwise = y : insertarOrdenado x ys


-- Ej 10
ordenamientoInsercion :: Ord a => [a] -> [a]
ordenamientoInsercion [] = []
ordenamientoInsercion (x:xs) = insertarOrdenado x (ordenamientoInsercion xs)


-- Ej 11
merge :: Ord a => [a] -> [a] -> [a]
merge [] ys = ys
merge xs [] = xs
merge (x:xs) (y:ys)
  | x <= y    = x : merge xs (y:ys)
  | otherwise = y : merge (x:xs) ys


-- Ej 12
fibonacci :: Int -> [Integer]
fibonacci n = take (n + 1) fibs
  where
    fibs = 0 : 1 : zipWith (+) fibs (tail fibs)


main :: IO ()
main = do
  print $ insertarOrdenado 3 [1,2,5,7]
  print $ ordenamientoInsercion [5,2,8,1,9]
  print $ merge [1,3,5] [2,4,6]
  print $ fibonacci 10