import Data.Char (digitToInt, isDigit, toUpper)


-- Ej 5
octalADecimal :: [Int] -> Int
octalADecimal digitos = sum [d * (8^i) | (d, i) <- zip digitos [0..]]
-- el zip digitos crea pares (7,0), (2,1), (1,2). se frena en la mas corta


-- Ej 6
baseADecimal :: Int -> [Int] -> Int
baseADecimal base digitos = sum [d * (base^i) | (d, i) <- zip digitos [0..]]

-- Versión recursiva: No creo que haga falta
baseADecimal' :: Int -> [Int] -> Int
baseADecimal' _ [] = 0
baseADecimal' base (x:xs) = x + base * baseADecimal' base xs


-- Ej 7
hexADecimal :: String -> Int
hexADecimal hex = sum [hexDigitToInt d * (16^i) | (d, i) <- zip hex [0..]]
  where
    hexDigitToInt c
      | isDigit c = digitToInt c
      | otherwise = case toUpper c of
                      'A' -> 10
                      'B' -> 11
                      'C' -> 12
                      'D' -> 13
                      'E' -> 14
                      'F' -> 15
                      _   -> 0


-- Ej 8
mcd :: Int -> Int -> Int
mcd a b
  | b == 0    = a
  | otherwise = mcd b (a `mod` b)



main :: IO ()
main = do
  print $ octalADecimal [7,2,1]
  print $ baseADecimal 8 [7,2,1]
  print $ baseADecimal 2 [1,0,1,1]
  print $ hexADecimal "1A3F"
  print $ mcd 48 18