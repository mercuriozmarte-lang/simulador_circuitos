-- Generado automaticamente desde el simulador

------------------------------------------
-- Entidad: chip_or4 (desde or4)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A
-- entradas(1) => B
-- entradas(2) => C
-- entradas(3) => D
-- salidas(0)  => OUT

entity chip_or4 is
    Port (
        entradas : in  STD_LOGIC_VECTOR(3 downto 0);
        salidas  : out STD_LOGIC_VECTOR(0 downto 0)
    );
end chip_or4;

architecture Behavioral of chip_or4 is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal n_2 : STD_LOGIC := '0';
    signal n_3 : STD_LOGIC := '0';
    signal n_4 : STD_LOGIC := '0';
    signal n_5 : STD_LOGIC := '0';
    signal n_6 : STD_LOGIC := '0';
    signal n_7 : STD_LOGIC := '0';
begin

    n_3 <= entradas(0);
    n_0 <= entradas(1);
    n_5 <= entradas(2);
    n_4 <= entradas(3);

    n_1 <= n_5 or n_4;
    n_2 <= n_3 or n_0;
    n_6 <= n_2 or n_1;
    n_7 <= n_6;

    salidas(0) <= n_7;

end Behavioral;

