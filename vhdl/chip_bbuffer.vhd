-- Generado automaticamente desde el simulador

------------------------------------------
-- Entidad: chip_buff (desde buff)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => D3
-- entradas(1) => D2
-- entradas(2) => D1
-- entradas(3) => D0
-- entradas(4) => ENABLE
-- salidas(0)  => O3
-- salidas(1)  => O2
-- salidas(2)  => O1
-- salidas(3)  => O0

entity chip_buff is
    Port (
        entradas : in  STD_LOGIC_VECTOR(4 downto 0);
        salidas  : out STD_LOGIC_VECTOR(3 downto 0)
    );
end chip_buff;

architecture Behavioral of chip_buff is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal n_2 : STD_LOGIC := '0';
    signal n_3 : STD_LOGIC := '0';
    signal n_4 : STD_LOGIC := '0';
    signal n_5 : STD_LOGIC := '0';
    signal n_6 : STD_LOGIC := '0';
    signal n_7 : STD_LOGIC := '0';
    signal n_8 : STD_LOGIC := '0';
    signal n_9 : STD_LOGIC := '0';
    signal n_10 : STD_LOGIC := '0';
    signal n_11 : STD_LOGIC := '0';
    signal n_12 : STD_LOGIC := '0';
begin

    n_10 <= entradas(0);
    n_6 <= entradas(1);
    n_3 <= entradas(2);
    n_9 <= entradas(3);
    n_5 <= entradas(4);

    n_0 <= n_5 and n_10;
    n_1 <= n_5 and n_3;
    n_2 <= n_11;
    n_4 <= n_0;
    n_7 <= n_5 and n_6;
    n_8 <= n_1;
    n_11 <= n_5 and n_9;
    n_12 <= n_7;

    salidas(0) <= n_4;
    salidas(1) <= n_12;
    salidas(2) <= n_8;
    salidas(3) <= n_2;

end Behavioral;

------------------------------------------
-- Entidad: chip_bbuffer (desde bbuffer)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => D7
-- entradas(1) => D6
-- entradas(2) => D5
-- entradas(3) => D4
-- entradas(4) => D3
-- entradas(5) => D2
-- entradas(6) => D1
-- entradas(7) => D0
-- entradas(8) => ENB
-- salidas(0)  => O7
-- salidas(1)  => O6
-- salidas(2)  => O5
-- salidas(3)  => O4
-- salidas(4)  => O3
-- salidas(5)  => O2
-- salidas(6)  => O1
-- salidas(7)  => O0

entity chip_bbuffer is
    Port (
        entradas : in  STD_LOGIC_VECTOR(8 downto 0);
        salidas  : out STD_LOGIC_VECTOR(7 downto 0)
    );
end chip_bbuffer;

architecture Behavioral of chip_bbuffer is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal sub_in_2  : STD_LOGIC_VECTOR(4 downto 0) := (others => '0');
    signal sub_out_2 : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
    signal n_3 : STD_LOGIC := '0';
    signal n_4 : STD_LOGIC := '0';
    signal n_5 : STD_LOGIC := '0';
    signal n_6 : STD_LOGIC := '0';
    signal n_7 : STD_LOGIC := '0';
    signal n_8 : STD_LOGIC := '0';
    signal n_9 : STD_LOGIC := '0';
    signal n_10 : STD_LOGIC := '0';
    signal n_11 : STD_LOGIC := '0';
    signal n_12 : STD_LOGIC := '0';
    signal n_13 : STD_LOGIC := '0';
    signal n_14 : STD_LOGIC := '0';
    signal n_15 : STD_LOGIC := '0';
    signal sub_in_16  : STD_LOGIC_VECTOR(4 downto 0) := (others => '0');
    signal sub_out_16 : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
    signal n_17 : STD_LOGIC := '0';
    signal n_18 : STD_LOGIC := '0';
begin

    n_0 <= entradas(0);
    n_3 <= entradas(1);
    n_13 <= entradas(2);
    n_14 <= entradas(3);
    n_7 <= entradas(4);
    n_8 <= entradas(5);
    n_4 <= entradas(6);
    n_5 <= entradas(7);
    n_6 <= entradas(8);

    n_1 <= sub_out_16(2);
    sub_in_2(0) <= n_7;
    sub_in_2(1) <= n_8;
    sub_in_2(2) <= n_4;
    sub_in_2(3) <= n_5;
    sub_in_2(4) <= n_6;
    u_2 : entity work.chip_buff
        port map (
            entradas => sub_in_2,
            salidas  => sub_out_2
        );

    n_9 <= sub_out_2(0);
    n_10 <= sub_out_16(3);
    n_11 <= sub_out_2(1);
    n_12 <= sub_out_2(2);
    n_15 <= sub_out_16(1);
    sub_in_16(0) <= n_0;
    sub_in_16(1) <= n_3;
    sub_in_16(2) <= n_13;
    sub_in_16(3) <= n_14;
    sub_in_16(4) <= n_6;
    u_16 : entity work.chip_buff
        port map (
            entradas => sub_in_16,
            salidas  => sub_out_16
        );

    n_17 <= sub_out_2(3);
    n_18 <= sub_out_16(0);

    salidas(0) <= n_18;
    salidas(1) <= n_15;
    salidas(2) <= n_1;
    salidas(3) <= n_10;
    salidas(4) <= n_9;
    salidas(5) <= n_11;
    salidas(6) <= n_12;
    salidas(7) <= n_17;

end Behavioral;

