library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

entity top_pruebas is
    Port (
        entradas_bus : in  STD_LOGIC_VECTOR(31 downto 0);
        salidas_bus  : out STD_LOGIC_VECTOR(31 downto 0)
    );
end top_pruebas;

architecture Behavioral of top_pruebas is
    signal sal_and3 : STD_LOGIC_VECTOR(0 downto 0);
begin

    -- Instancia del chip generado desde Rust
    u_and3 : entity work.chip_and3
        port map (
            entradas => entradas_bus(2 downto 0),
            salidas  => sal_and3
        );

    -- Volcamos la salida al bus general de 32 bits
    salidas_bus(0) <= sal_and3(0);
    salidas_bus(31 downto 1) <= (others => '0');

end Behavioral;
