-- Generado automaticamente desde el simulador

------------------------------------------
-- Entidad: chip_and3 (desde and3)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A
-- entradas(1) => B
-- entradas(2) => C
-- salidas(0)  => OUT

entity chip_and3 is
    Port (
        entradas : in  STD_LOGIC_VECTOR(2 downto 0);
        salidas  : out STD_LOGIC_VECTOR(0 downto 0)
    );
end chip_and3;

architecture Behavioral of chip_and3 is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal n_2 : STD_LOGIC := '0';
    signal n_3 : STD_LOGIC := '0';
    signal n_4 : STD_LOGIC := '0';
    signal n_5 : STD_LOGIC := '0';
begin

    n_1 <= entradas(0);
    n_3 <= entradas(1);
    n_2 <= entradas(2);

    n_0 <= n_1 and n_3;
    n_4 <= n_5;
    n_5 <= n_0 and n_2;

    salidas(0) <= n_4;

end Behavioral;

