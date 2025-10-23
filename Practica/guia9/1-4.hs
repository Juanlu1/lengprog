-- Ej 1
ternas :: [[Int]]
ternas = [[p, q, r] | p <- [1..10], q <- [1..10], r <- [1..10]]

-- \leq = <=


-- Ej 2
triangulosRectangulos :: [[Int]]
triangulosRectangulos = [[p, q, r] | p <- [1..10], 
                                      q <- [1..10], 
                                      r <- [1..10],
                                      p^2 + q^2 == r^2]



triangulosRectangulos2 :: [[Int]]
triangulosRectangulos2 = [[p, q, r] | t <- ternas, let [p, q, r] = t, p^2 + q^2 == r^2]


-- Ej 3
trianguloP24 :: [[Int]]
trianguloP24 = [[p, q, r] | p <- [1..24], 
                            q <- [1..24], 
                            r <- [1..24], 
                            p^2 + q^2 == r^2, 
                            p + q + r == 24]



-- Ej 4

cesar :: Int -> String -> String
cesar 0 xs = xs
cesar n xs = cesar (n-1) (tail xs ++ [head xs])


cesar2 :: Int -> String -> String
cesar2 number text = drop shift text ++ take shift text
    where shift = number `mod` length text



main :: IO ()
main = do

  
  print trianguloP24
  

