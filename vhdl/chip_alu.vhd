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
-- Entidad: chip_8buffer (desde 8buffer)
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

entity chip_8buffer is
    Port (
        entradas : in  STD_LOGIC_VECTOR(8 downto 0);
        salidas  : out STD_LOGIC_VECTOR(7 downto 0)
    );
end chip_8buffer;

architecture Behavioral of chip_8buffer is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal n_2 : STD_LOGIC := '0';
    signal sub_in_3  : STD_LOGIC_VECTOR(4 downto 0) := (others => '0');
    signal sub_out_3 : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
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

    n_12 <= entradas(0);
    n_13 <= entradas(1);
    n_10 <= entradas(2);
    n_8 <= entradas(3);
    n_11 <= entradas(4);
    n_2 <= entradas(5);
    n_1 <= entradas(6);
    n_0 <= entradas(7);
    n_14 <= entradas(8);

    sub_in_3(0) <= n_11;
    sub_in_3(1) <= n_2;
    sub_in_3(2) <= n_1;
    sub_in_3(3) <= n_0;
    sub_in_3(4) <= n_14;
    u_3 : entity work.chip_buff
        port map (
            entradas => sub_in_3,
            salidas  => sub_out_3
        );

    n_4 <= sub_out_3(2);
    n_5 <= sub_out_3(1);
    n_6 <= sub_out_16(0);
    n_7 <= sub_out_16(3);
    n_9 <= sub_out_3(3);
    n_15 <= sub_out_16(2);
    sub_in_16(0) <= n_12;
    sub_in_16(1) <= n_13;
    sub_in_16(2) <= n_10;
    sub_in_16(3) <= n_8;
    sub_in_16(4) <= n_14;
    u_16 : entity work.chip_buff
        port map (
            entradas => sub_in_16,
            salidas  => sub_out_16
        );

    n_17 <= sub_out_3(0);
    n_18 <= sub_out_16(1);

    salidas(0) <= n_6;
    salidas(1) <= n_18;
    salidas(2) <= n_15;
    salidas(3) <= n_7;
    salidas(4) <= n_17;
    salidas(5) <= n_5;
    salidas(6) <= n_4;
    salidas(7) <= n_9;

end Behavioral;

------------------------------------------
-- Entidad: chip_logicchip (desde logicchip)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A7
-- entradas(1) => A6
-- entradas(2) => A5
-- entradas(3) => A4
-- entradas(4) => A3
-- entradas(5) => A2
-- entradas(6) => A1
-- entradas(7) => A0
-- entradas(8) => B7
-- entradas(9) => B6
-- entradas(10) => B5
-- entradas(11) => B4
-- entradas(12) => B3
-- entradas(13) => B2
-- entradas(14) => B1
-- entradas(15) => B0
-- entradas(16) => NOT
-- entradas(17) => AND
-- entradas(18) => OR
-- entradas(19) => XOR
-- salidas(0)  => O7
-- salidas(1)  => O6
-- salidas(2)  => O5
-- salidas(3)  => O4
-- salidas(4)  => O3
-- salidas(5)  => O2
-- salidas(6)  => O1
-- salidas(7)  => O0

entity chip_logicchip is
    Port (
        entradas : in  STD_LOGIC_VECTOR(19 downto 0);
        salidas  : out STD_LOGIC_VECTOR(7 downto 0)
    );
end chip_logicchip;

architecture Behavioral of chip_logicchip is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal n_2 : STD_LOGIC := '0';
    signal n_3 : STD_LOGIC := '0';
    signal n_4 : STD_LOGIC := '0';
    signal n_5 : STD_LOGIC := '0';
    signal n_6 : STD_LOGIC := '0';
    signal n_8 : STD_LOGIC := '0';
    signal n_9 : STD_LOGIC := '0';
    signal n_10 : STD_LOGIC := '0';
    signal n_11 : STD_LOGIC := '0';
    signal n_12 : STD_LOGIC := '0';
    signal n_13 : STD_LOGIC := '0';
    signal n_14 : STD_LOGIC := '0';
    signal n_16 : STD_LOGIC := '0';
    signal n_18 : STD_LOGIC := '0';
    signal n_19 : STD_LOGIC := '0';
    signal n_20 : STD_LOGIC := '0';
    signal n_21 : STD_LOGIC := '0';
    signal n_22 : STD_LOGIC := '0';
    signal n_23 : STD_LOGIC := '0';
    signal n_24 : STD_LOGIC := '0';
    signal n_25 : STD_LOGIC := '0';
    signal n_27 : STD_LOGIC := '0';
    signal n_28 : STD_LOGIC := '0';
    signal n_29 : STD_LOGIC := '0';
    signal n_31 : STD_LOGIC := '0';
    signal n_32 : STD_LOGIC := '0';
    signal n_33 : STD_LOGIC := '0';
    signal n_34 : STD_LOGIC := '0';
    signal n_35 : STD_LOGIC := '0';
    signal n_36 : STD_LOGIC := '0';
    signal n_37 : STD_LOGIC := '0';
    signal n_40 : STD_LOGIC := '0';
    signal n_41 : STD_LOGIC := '0';
    signal n_42 : STD_LOGIC := '0';
    signal n_43 : STD_LOGIC := '0';
    signal n_45 : STD_LOGIC := '0';
    signal n_46 : STD_LOGIC := '0';
    signal n_47 : STD_LOGIC := '0';
    signal n_48 : STD_LOGIC := '0';
    signal n_51 : STD_LOGIC := '0';
    signal sub_in_52  : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal sub_out_52 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal n_53 : STD_LOGIC := '0';
    signal n_54 : STD_LOGIC := '0';
    signal n_55 : STD_LOGIC := '0';
    signal n_56 : STD_LOGIC := '0';
    signal n_57 : STD_LOGIC := '0';
    signal n_58 : STD_LOGIC := '0';
    signal sub_in_59  : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal sub_out_59 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal n_61 : STD_LOGIC := '0';
    signal n_62 : STD_LOGIC := '0';
    signal n_63 : STD_LOGIC := '0';
    signal n_65 : STD_LOGIC := '0';
    signal n_66 : STD_LOGIC := '0';
    signal sub_in_67  : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal sub_out_67 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal n_70 : STD_LOGIC := '0';
    signal n_71 : STD_LOGIC := '0';
    signal n_72 : STD_LOGIC := '0';
    signal n_73 : STD_LOGIC := '0';
    signal n_74 : STD_LOGIC := '0';
    signal n_75 : STD_LOGIC := '0';
    signal n_76 : STD_LOGIC := '0';
    signal sub_in_77  : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal sub_out_77 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal bus_26 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal bus_50 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal bus_69 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
begin

    n_43 <= entradas(0);
    n_76 <= entradas(1);
    n_9 <= entradas(2);
    n_45 <= entradas(3);
    n_48 <= entradas(4);
    n_46 <= entradas(5);
    n_47 <= entradas(6);
    n_42 <= entradas(7);
    n_35 <= entradas(8);
    n_36 <= entradas(9);
    n_37 <= entradas(10);
    n_6 <= entradas(11);
    n_8 <= entradas(12);
    n_65 <= entradas(13);
    n_3 <= entradas(14);
    n_53 <= entradas(15);
    n_51 <= entradas(16);
    n_19 <= entradas(17);
    n_25 <= entradas(18);
    n_4 <= entradas(19);

    bus_26(0) <= (sub_out_52(0) or sub_out_59(0) or sub_out_77(0) or sub_out_67(0));
    bus_26(1) <= (sub_out_52(1) or sub_out_77(1) or sub_out_59(1) or sub_out_67(1));
    bus_26(2) <= (sub_out_52(2) or sub_out_77(2) or sub_out_67(2) or sub_out_59(2));
    bus_26(3) <= (sub_out_59(3) or sub_out_52(3) or sub_out_67(3) or sub_out_77(3));
    bus_26(4) <= (sub_out_59(4) or sub_out_77(4) or sub_out_52(4) or sub_out_67(4));
    bus_26(5) <= (sub_out_67(5) or sub_out_52(5) or sub_out_77(5) or sub_out_59(5));
    bus_26(6) <= (sub_out_59(6) or sub_out_77(6) or sub_out_52(6) or sub_out_67(6));
    bus_26(7) <= (sub_out_67(7) or sub_out_77(7) or sub_out_52(7) or sub_out_59(7));
    bus_50(0) <= n_43;
    bus_50(1) <= n_76;
    bus_50(2) <= n_9;
    bus_50(3) <= n_45;
    bus_50(4) <= n_48;
    bus_50(5) <= n_46;
    bus_50(6) <= n_47;
    bus_50(7) <= n_42;
    bus_69(0) <= n_35;
    bus_69(1) <= n_36;
    bus_69(2) <= n_37;
    bus_69(3) <= n_6;
    bus_69(4) <= n_8;
    bus_69(5) <= n_65;
    bus_69(6) <= n_3;
    bus_69(7) <= n_53;

    n_0 <= bus_26(5);
    n_1 <= bus_50(5) xor bus_69(5);
    n_2 <= bus_26(2);
    n_5 <= bus_26(7);
    n_10 <= bus_50(3) and bus_69(3);
    n_11 <= bus_50(4) and bus_69(4);
    n_12 <= bus_50(7) or bus_69(7);
    n_13 <= bus_50(0) and bus_69(0);
    n_14 <= bus_50(1) and bus_69(1);
    n_16 <= bus_50(2) or bus_69(2);
    n_18 <= bus_50(3) or bus_69(3);
    n_20 <= bus_50(0) xor bus_69(0);
    n_21 <= not bus_50(1);
    n_22 <= bus_50(0) or bus_69(0);
    n_23 <= bus_26(4);
    n_24 <= bus_50(1) xor bus_69(1);
    n_27 <= not bus_50(7);
    n_28 <= not bus_50(0);
    n_29 <= bus_50(3) xor bus_69(3);
    n_31 <= bus_50(1) or bus_69(1);
    n_32 <= bus_26(6);
    n_33 <= not bus_50(4);
    n_34 <= not bus_50(3);
    n_40 <= bus_50(2) xor bus_69(2);
    n_41 <= bus_50(6) xor bus_69(6);
    sub_in_52(0) <= n_13;
    sub_in_52(1) <= n_14;
    sub_in_52(2) <= n_54;
    sub_in_52(3) <= n_10;
    sub_in_52(4) <= n_11;
    sub_in_52(5) <= n_62;
    sub_in_52(6) <= n_58;
    sub_in_52(7) <= n_63;
    sub_in_52(8) <= n_19;
    u_52 : entity work.chip_8buffer
        port map (
            entradas => sub_in_52,
            salidas  => sub_out_52
        );

    n_54 <= bus_50(2) and bus_69(2);
    n_55 <= bus_50(7) xor bus_69(7);
    n_56 <= bus_50(6) or bus_69(6);
    n_57 <= bus_50(5) or bus_69(5);
    n_58 <= bus_50(6) and bus_69(6);
    sub_in_59(0) <= n_22;
    sub_in_59(1) <= n_31;
    sub_in_59(2) <= n_16;
    sub_in_59(3) <= n_18;
    sub_in_59(4) <= n_75;
    sub_in_59(5) <= n_57;
    sub_in_59(6) <= n_56;
    sub_in_59(7) <= n_12;
    sub_in_59(8) <= n_25;
    u_59 : entity work.chip_8buffer
        port map (
            entradas => sub_in_59,
            salidas  => sub_out_59
        );

    n_61 <= bus_50(4) xor bus_69(4);
    n_62 <= bus_50(5) and bus_69(5);
    n_63 <= bus_50(7) and bus_69(7);
    n_66 <= not bus_50(2);
    sub_in_67(0) <= n_28;
    sub_in_67(1) <= n_21;
    sub_in_67(2) <= n_66;
    sub_in_67(3) <= n_34;
    sub_in_67(4) <= n_33;
    sub_in_67(5) <= n_71;
    sub_in_67(6) <= n_72;
    sub_in_67(7) <= n_27;
    sub_in_67(8) <= n_51;
    u_67 : entity work.chip_8buffer
        port map (
            entradas => sub_in_67,
            salidas  => sub_out_67
        );

    n_70 <= bus_26(0);
    n_71 <= not bus_50(5);
    n_72 <= not bus_50(6);
    n_73 <= bus_26(1);
    n_74 <= bus_26(3);
    n_75 <= bus_50(4) or bus_69(4);
    sub_in_77(0) <= n_20;
    sub_in_77(1) <= n_24;
    sub_in_77(2) <= n_40;
    sub_in_77(3) <= n_29;
    sub_in_77(4) <= n_61;
    sub_in_77(5) <= n_1;
    sub_in_77(6) <= n_41;
    sub_in_77(7) <= n_55;
    sub_in_77(8) <= n_4;
    u_77 : entity work.chip_8buffer
        port map (
            entradas => sub_in_77,
            salidas  => sub_out_77
        );


    salidas(0) <= n_70;
    salidas(1) <= n_73;
    salidas(2) <= n_2;
    salidas(3) <= n_74;
    salidas(4) <= n_23;
    salidas(5) <= n_0;
    salidas(6) <= n_32;
    salidas(7) <= n_5;

end Behavioral;

------------------------------------------
-- Entidad: chip_and4 (desde and4)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A
-- entradas(1) => B
-- entradas(2) => C
-- entradas(3) => D
-- salidas(0)  => OUT

entity chip_and4 is
    Port (
        entradas : in  STD_LOGIC_VECTOR(3 downto 0);
        salidas  : out STD_LOGIC_VECTOR(0 downto 0)
    );
end chip_and4;

architecture Behavioral of chip_and4 is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal n_2 : STD_LOGIC := '0';
    signal n_3 : STD_LOGIC := '0';
    signal n_4 : STD_LOGIC := '0';
    signal n_5 : STD_LOGIC := '0';
    signal n_6 : STD_LOGIC := '0';
    signal n_7 : STD_LOGIC := '0';
begin

    n_1 <= entradas(0);
    n_0 <= entradas(1);
    n_4 <= entradas(2);
    n_7 <= entradas(3);

    n_2 <= n_1 and n_0;
    n_3 <= n_2 and n_4;
    n_5 <= n_3 and n_7;
    n_6 <= n_5;

    salidas(0) <= n_6;

end Behavioral;

------------------------------------------
-- Entidad: chip_comparator (desde comparator)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A
-- entradas(1) => B
-- salidas(0)  => A>B
-- salidas(1)  => A=B
-- salidas(2)  => A<B

entity chip_comparator is
    Port (
        entradas : in  STD_LOGIC_VECTOR(1 downto 0);
        salidas  : out STD_LOGIC_VECTOR(2 downto 0)
    );
end chip_comparator;

architecture Behavioral of chip_comparator is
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
begin

    n_1 <= entradas(0);
    n_0 <= entradas(1);

    n_2 <= not n_0;
    n_3 <= n_1 and n_2;
    n_4 <= n_8 and n_0;
    n_5 <= n_3;
    n_6 <= not (n_3 xor n_4);
    n_7 <= n_6;
    n_8 <= not n_1;
    n_9 <= n_4;

    salidas(0) <= n_5;
    salidas(1) <= n_7;
    salidas(2) <= n_9;

end Behavioral;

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

------------------------------------------
-- Entidad: chip_4bitcomp (desde 4bitcomp)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A3
-- entradas(1) => A2
-- entradas(2) => A1
-- entradas(3) => A0
-- entradas(4) => B3
-- entradas(5) => B2
-- entradas(6) => B1
-- entradas(7) => B0
-- salidas(0)  => A>B
-- salidas(1)  => A=B
-- salidas(2)  => A<B

entity chip_4bitcomp is
    Port (
        entradas : in  STD_LOGIC_VECTOR(7 downto 0);
        salidas  : out STD_LOGIC_VECTOR(2 downto 0)
    );
end chip_4bitcomp;

architecture Behavioral of chip_4bitcomp is
    signal n_0 : STD_LOGIC := '0';
    signal sub_in_2  : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
    signal sub_out_2 : STD_LOGIC_VECTOR(0 downto 0) := (others => '0');
    signal n_4 : STD_LOGIC := '0';
    signal sub_in_6  : STD_LOGIC_VECTOR(1 downto 0) := (others => '0');
    signal sub_out_6 : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal n_7 : STD_LOGIC := '0';
    signal sub_in_8  : STD_LOGIC_VECTOR(1 downto 0) := (others => '0');
    signal sub_out_8 : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal n_9 : STD_LOGIC := '0';
    signal n_10 : STD_LOGIC := '0';
    signal n_11 : STD_LOGIC := '0';
    signal sub_in_12  : STD_LOGIC_VECTOR(1 downto 0) := (others => '0');
    signal sub_out_12 : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal sub_in_13  : STD_LOGIC_VECTOR(1 downto 0) := (others => '0');
    signal sub_out_13 : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal n_14 : STD_LOGIC := '0';
    signal n_15 : STD_LOGIC := '0';
    signal n_17 : STD_LOGIC := '0';
    signal n_18 : STD_LOGIC := '0';
    signal n_19 : STD_LOGIC := '0';
    signal sub_in_21  : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
    signal sub_out_21 : STD_LOGIC_VECTOR(0 downto 0) := (others => '0');
    signal n_22 : STD_LOGIC := '0';
    signal n_23 : STD_LOGIC := '0';
    signal sub_in_24  : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal sub_out_24 : STD_LOGIC_VECTOR(0 downto 0) := (others => '0');
    signal n_25 : STD_LOGIC := '0';
    signal n_26 : STD_LOGIC := '0';
    signal n_27 : STD_LOGIC := '0';
    signal n_28 : STD_LOGIC := '0';
    signal sub_in_30  : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
    signal sub_out_30 : STD_LOGIC_VECTOR(0 downto 0) := (others => '0');
    signal bus_16 : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
    signal bus_20 : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
begin

    n_26 <= entradas(0);
    n_28 <= entradas(1);
    n_19 <= entradas(2);
    n_17 <= entradas(3);
    n_0 <= entradas(4);
    n_18 <= entradas(5);
    n_11 <= entradas(6);
    n_25 <= entradas(7);

    bus_16(0) <= n_26;
    bus_16(1) <= n_28;
    bus_16(2) <= n_19;
    bus_16(3) <= n_17;
    bus_20(0) <= n_0;
    bus_20(1) <= n_18;
    bus_20(2) <= n_11;
    bus_20(3) <= n_25;

    sub_in_2(0) <= sub_out_6(1);
    sub_in_2(1) <= sub_out_12(1);
    sub_in_2(2) <= sub_out_8(1);
    sub_in_2(3) <= sub_out_13(0);
    u_2 : entity work.chip_and4
        port map (
            entradas => sub_in_2,
            salidas  => sub_out_2
        );

    n_4 <= sub_out_6(1) and sub_out_12(0);
    sub_in_6(0) <= bus_16(0);
    sub_in_6(1) <= bus_20(0);
    u_6 : entity work.chip_comparator
        port map (
            entradas => sub_in_6,
            salidas  => sub_out_6
        );

    n_7 <= not (bus_16(2) xor bus_20(2));
    sub_in_8(0) <= bus_16(2);
    sub_in_8(1) <= bus_20(2);
    u_8 : entity work.chip_comparator
        port map (
            entradas => sub_in_8,
            salidas  => sub_out_8
        );

    n_9 <= not (bus_16(0) xor bus_20(0));
    n_10 <= n_14;
    sub_in_12(0) <= bus_16(1);
    sub_in_12(1) <= bus_20(1);
    u_12 : entity work.chip_comparator
        port map (
            entradas => sub_in_12,
            salidas  => sub_out_12
        );

    sub_in_13(0) <= bus_16(3);
    sub_in_13(1) <= bus_20(3);
    u_13 : entity work.chip_comparator
        port map (
            entradas => sub_in_13,
            salidas  => sub_out_13
        );

    n_14 <= not (sub_out_21(0) or sub_out_30(0));
    n_15 <= not (bus_16(3) xor bus_20(3));
    sub_in_21(0) <= n_9;
    sub_in_21(1) <= n_23;
    sub_in_21(2) <= n_7;
    sub_in_21(3) <= n_15;
    u_21 : entity work.chip_and4
        port map (
            entradas => sub_in_21,
            salidas  => sub_out_21
        );

    n_22 <= sub_out_30(0);
    n_23 <= not (bus_16(1) xor bus_20(1));
    sub_in_24(0) <= sub_out_6(1);
    sub_in_24(1) <= sub_out_12(1);
    sub_in_24(2) <= sub_out_8(0);
    u_24 : entity work.chip_and3
        port map (
            entradas => sub_in_24,
            salidas  => sub_out_24
        );

    n_27 <= sub_out_21(0);
    sub_in_30(0) <= sub_out_6(0);
    sub_in_30(1) <= n_4;
    sub_in_30(2) <= sub_out_24(0);
    sub_in_30(3) <= sub_out_2(0);
    u_30 : entity work.chip_or4
        port map (
            entradas => sub_in_30,
            salidas  => sub_out_30
        );


    salidas(0) <= n_22;
    salidas(1) <= n_27;
    salidas(2) <= n_10;

end Behavioral;

------------------------------------------
-- Entidad: chip_8bitcomp (desde 8bitcomp)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A7
-- entradas(1) => A6
-- entradas(2) => A5
-- entradas(3) => A4
-- entradas(4) => A3
-- entradas(5) => A2
-- entradas(6) => A1
-- entradas(7) => A0
-- entradas(8) => B7
-- entradas(9) => B6
-- entradas(10) => B5
-- entradas(11) => B4
-- entradas(12) => B3
-- entradas(13) => B2
-- entradas(14) => B1
-- entradas(15) => B0
-- salidas(0)  => A>B
-- salidas(1)  => A=B
-- salidas(2)  => A<B

entity chip_8bitcomp is
    Port (
        entradas : in  STD_LOGIC_VECTOR(15 downto 0);
        salidas  : out STD_LOGIC_VECTOR(2 downto 0)
    );
end chip_8bitcomp;

architecture Behavioral of chip_8bitcomp is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal n_2 : STD_LOGIC := '0';
    signal n_3 : STD_LOGIC := '0';
    signal n_4 : STD_LOGIC := '0';
    signal n_5 : STD_LOGIC := '0';
    signal n_6 : STD_LOGIC := '0';
    signal sub_in_7  : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal sub_out_7 : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal n_8 : STD_LOGIC := '0';
    signal n_9 : STD_LOGIC := '0';
    signal n_10 : STD_LOGIC := '0';
    signal n_11 : STD_LOGIC := '0';
    signal n_12 : STD_LOGIC := '0';
    signal n_13 : STD_LOGIC := '0';
    signal n_14 : STD_LOGIC := '0';
    signal n_15 : STD_LOGIC := '0';
    signal n_16 : STD_LOGIC := '0';
    signal n_17 : STD_LOGIC := '0';
    signal n_18 : STD_LOGIC := '0';
    signal n_19 : STD_LOGIC := '0';
    signal n_20 : STD_LOGIC := '0';
    signal n_21 : STD_LOGIC := '0';
    signal sub_in_22  : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal sub_out_22 : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal n_23 : STD_LOGIC := '0';
    signal n_24 : STD_LOGIC := '0';
    signal n_25 : STD_LOGIC := '0';
begin

    n_10 <= entradas(0);
    n_13 <= entradas(1);
    n_18 <= entradas(2);
    n_1 <= entradas(3);
    n_25 <= entradas(4);
    n_19 <= entradas(5);
    n_8 <= entradas(6);
    n_20 <= entradas(7);
    n_3 <= entradas(8);
    n_12 <= entradas(9);
    n_16 <= entradas(10);
    n_17 <= entradas(11);
    n_4 <= entradas(12);
    n_6 <= entradas(13);
    n_2 <= entradas(14);
    n_9 <= entradas(15);

    n_0 <= n_15;
    n_5 <= sub_out_7(1) and sub_out_22(0);
    sub_in_7(0) <= n_10;
    sub_in_7(1) <= n_13;
    sub_in_7(2) <= n_18;
    sub_in_7(3) <= n_1;
    sub_in_7(4) <= n_3;
    sub_in_7(5) <= n_12;
    sub_in_7(6) <= n_16;
    sub_in_7(7) <= n_17;
    u_7 : entity work.chip_4bitcomp
        port map (
            entradas => sub_in_7,
            salidas  => sub_out_7
        );

    n_11 <= n_24;
    n_14 <= n_21;
    n_15 <= sub_out_7(1) and sub_out_22(1);
    n_21 <= sub_out_7(0) or n_5;
    sub_in_22(0) <= n_25;
    sub_in_22(1) <= n_19;
    sub_in_22(2) <= n_8;
    sub_in_22(3) <= n_20;
    sub_in_22(4) <= n_4;
    sub_in_22(5) <= n_6;
    sub_in_22(6) <= n_2;
    sub_in_22(7) <= n_9;
    u_22 : entity work.chip_4bitcomp
        port map (
            entradas => sub_in_22,
            salidas  => sub_out_22
        );

    n_23 <= sub_out_7(1) and sub_out_22(2);
    n_24 <= sub_out_7(2) or n_23;

    salidas(0) <= n_14;
    salidas(1) <= n_0;
    salidas(2) <= n_11;

end Behavioral;

------------------------------------------
-- Entidad: chip_adder (desde adder)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A
-- entradas(1) => B
-- entradas(2) => CIN
-- salidas(0)  => SUM
-- salidas(1)  => COUT

entity chip_adder is
    Port (
        entradas : in  STD_LOGIC_VECTOR(2 downto 0);
        salidas  : out STD_LOGIC_VECTOR(1 downto 0)
    );
end chip_adder;

architecture Behavioral of chip_adder is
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
begin

    n_7 <= entradas(0);
    n_0 <= entradas(1);
    n_6 <= entradas(2);

    n_1 <= n_7 and n_0;
    n_2 <= n_5 or n_1;
    n_3 <= n_2;
    n_4 <= n_7 xor n_0;
    n_5 <= n_4 and n_6;
    n_8 <= n_4 xor n_6;
    n_9 <= n_8;

    salidas(0) <= n_9;
    salidas(1) <= n_3;

end Behavioral;

------------------------------------------
-- Entidad: chip_adder4 (desde adder4)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A3
-- entradas(1) => A2
-- entradas(2) => A1
-- entradas(3) => A0
-- entradas(4) => B3
-- entradas(5) => B2
-- entradas(6) => B1
-- entradas(7) => B0
-- entradas(8) => CIN
-- salidas(0)  => COUT
-- salidas(1)  => S3
-- salidas(2)  => S2
-- salidas(3)  => S1
-- salidas(4)  => S0

entity chip_adder4 is
    Port (
        entradas : in  STD_LOGIC_VECTOR(8 downto 0);
        salidas  : out STD_LOGIC_VECTOR(4 downto 0)
    );
end chip_adder4;

architecture Behavioral of chip_adder4 is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal n_2 : STD_LOGIC := '0';
    signal n_3 : STD_LOGIC := '0';
    signal n_4 : STD_LOGIC := '0';
    signal n_5 : STD_LOGIC := '0';
    signal sub_in_6  : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal sub_out_6 : STD_LOGIC_VECTOR(1 downto 0) := (others => '0');
    signal n_7 : STD_LOGIC := '0';
    signal n_8 : STD_LOGIC := '0';
    signal n_9 : STD_LOGIC := '0';
    signal n_10 : STD_LOGIC := '0';
    signal n_11 : STD_LOGIC := '0';
    signal sub_in_12  : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal sub_out_12 : STD_LOGIC_VECTOR(1 downto 0) := (others => '0');
    signal sub_in_13  : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal sub_out_13 : STD_LOGIC_VECTOR(1 downto 0) := (others => '0');
    signal n_14 : STD_LOGIC := '0';
    signal n_15 : STD_LOGIC := '0';
    signal n_16 : STD_LOGIC := '0';
    signal sub_in_17  : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal sub_out_17 : STD_LOGIC_VECTOR(1 downto 0) := (others => '0');
begin

    n_14 <= entradas(0);
    n_7 <= entradas(1);
    n_5 <= entradas(2);
    n_8 <= entradas(3);
    n_1 <= entradas(4);
    n_3 <= entradas(5);
    n_10 <= entradas(6);
    n_4 <= entradas(7);
    n_2 <= entradas(8);

    n_0 <= sub_out_13(0);
    sub_in_6(0) <= n_14;
    sub_in_6(1) <= n_1;
    sub_in_6(2) <= sub_out_12(1);
    u_6 : entity work.chip_adder
        port map (
            entradas => sub_in_6,
            salidas  => sub_out_6
        );

    n_9 <= sub_out_6(0);
    n_11 <= sub_out_17(0);
    sub_in_12(0) <= n_7;
    sub_in_12(1) <= n_3;
    sub_in_12(2) <= sub_out_17(1);
    u_12 : entity work.chip_adder
        port map (
            entradas => sub_in_12,
            salidas  => sub_out_12
        );

    sub_in_13(0) <= n_8;
    sub_in_13(1) <= n_4;
    sub_in_13(2) <= n_2;
    u_13 : entity work.chip_adder
        port map (
            entradas => sub_in_13,
            salidas  => sub_out_13
        );

    n_15 <= sub_out_12(0);
    n_16 <= sub_out_6(1);
    sub_in_17(0) <= n_5;
    sub_in_17(1) <= n_10;
    sub_in_17(2) <= sub_out_13(1);
    u_17 : entity work.chip_adder
        port map (
            entradas => sub_in_17,
            salidas  => sub_out_17
        );


    salidas(0) <= n_16;
    salidas(1) <= n_9;
    salidas(2) <= n_15;
    salidas(3) <= n_11;
    salidas(4) <= n_0;

end Behavioral;

------------------------------------------
-- Entidad: chip_adder8 (desde adder8)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => B7
-- entradas(1) => B6
-- entradas(2) => B5
-- entradas(3) => B4
-- entradas(4) => B3
-- entradas(5) => B2
-- entradas(6) => B1
-- entradas(7) => B0
-- entradas(8) => A7
-- entradas(9) => A6
-- entradas(10) => A5
-- entradas(11) => A4
-- entradas(12) => A3
-- entradas(13) => A2
-- entradas(14) => A1
-- entradas(15) => A0
-- entradas(16) => CIN
-- salidas(0)  => COUT
-- salidas(1)  => O7
-- salidas(2)  => O6
-- salidas(3)  => O5
-- salidas(4)  => O4
-- salidas(5)  => O3
-- salidas(6)  => O2
-- salidas(7)  => O1
-- salidas(8)  => O0

entity chip_adder8 is
    Port (
        entradas : in  STD_LOGIC_VECTOR(16 downto 0);
        salidas  : out STD_LOGIC_VECTOR(8 downto 0)
    );
end chip_adder8;

architecture Behavioral of chip_adder8 is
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
    signal n_13 : STD_LOGIC := '0';
    signal n_14 : STD_LOGIC := '0';
    signal n_15 : STD_LOGIC := '0';
    signal sub_in_16  : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal sub_out_16 : STD_LOGIC_VECTOR(4 downto 0) := (others => '0');
    signal n_17 : STD_LOGIC := '0';
    signal n_18 : STD_LOGIC := '0';
    signal n_19 : STD_LOGIC := '0';
    signal n_20 : STD_LOGIC := '0';
    signal n_21 : STD_LOGIC := '0';
    signal sub_in_22  : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal sub_out_22 : STD_LOGIC_VECTOR(4 downto 0) := (others => '0');
    signal n_23 : STD_LOGIC := '0';
    signal n_24 : STD_LOGIC := '0';
    signal n_25 : STD_LOGIC := '0';
    signal n_26 : STD_LOGIC := '0';
    signal n_27 : STD_LOGIC := '0';
begin

    n_13 <= entradas(0);
    n_12 <= entradas(1);
    n_10 <= entradas(2);
    n_9 <= entradas(3);
    n_8 <= entradas(4);
    n_7 <= entradas(5);
    n_6 <= entradas(6);
    n_23 <= entradas(7);
    n_14 <= entradas(8);
    n_0 <= entradas(9);
    n_11 <= entradas(10);
    n_1 <= entradas(11);
    n_25 <= entradas(12);
    n_2 <= entradas(13);
    n_3 <= entradas(14);
    n_4 <= entradas(15);
    n_15 <= entradas(16);

    n_5 <= sub_out_22(4);
    sub_in_16(0) <= n_14;
    sub_in_16(1) <= n_0;
    sub_in_16(2) <= n_11;
    sub_in_16(3) <= n_1;
    sub_in_16(4) <= n_13;
    sub_in_16(5) <= n_12;
    sub_in_16(6) <= n_10;
    sub_in_16(7) <= n_9;
    sub_in_16(8) <= sub_out_22(0);
    u_16 : entity work.chip_adder4
        port map (
            entradas => sub_in_16,
            salidas  => sub_out_16
        );

    n_17 <= sub_out_22(3);
    n_18 <= sub_out_16(3);
    n_19 <= sub_out_22(2);
    n_20 <= sub_out_22(1);
    n_21 <= sub_out_16(4);
    sub_in_22(0) <= n_25;
    sub_in_22(1) <= n_2;
    sub_in_22(2) <= n_3;
    sub_in_22(3) <= n_4;
    sub_in_22(4) <= n_8;
    sub_in_22(5) <= n_7;
    sub_in_22(6) <= n_6;
    sub_in_22(7) <= n_23;
    sub_in_22(8) <= n_15;
    u_22 : entity work.chip_adder4
        port map (
            entradas => sub_in_22,
            salidas  => sub_out_22
        );

    n_24 <= sub_out_16(2);
    n_26 <= sub_out_16(0);
    n_27 <= sub_out_16(1);

    salidas(0) <= n_26;
    salidas(1) <= n_27;
    salidas(2) <= n_24;
    salidas(3) <= n_18;
    salidas(4) <= n_21;
    salidas(5) <= n_20;
    salidas(6) <= n_19;
    salidas(7) <= n_17;
    salidas(8) <= n_5;

end Behavioral;

------------------------------------------
-- Entidad: chip_8bitaddsub (desde 8bitaddsub)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => B7
-- entradas(1) => B6
-- entradas(2) => B5
-- entradas(3) => B4
-- entradas(4) => B3
-- entradas(5) => B2
-- entradas(6) => B1
-- entradas(7) => B0
-- entradas(8) => A7
-- entradas(9) => A6
-- entradas(10) => A5
-- entradas(11) => A4
-- entradas(12) => A3
-- entradas(13) => A2
-- entradas(14) => A1
-- entradas(15) => A0
-- entradas(16) => CIN
-- entradas(17) => SUBTRACT
-- salidas(0)  => COUT
-- salidas(1)  => D7
-- salidas(2)  => D6
-- salidas(3)  => D5
-- salidas(4)  => D4
-- salidas(5)  => D3
-- salidas(6)  => D2
-- salidas(7)  => D1
-- salidas(8)  => D0

entity chip_8bitaddsub is
    Port (
        entradas : in  STD_LOGIC_VECTOR(17 downto 0);
        salidas  : out STD_LOGIC_VECTOR(8 downto 0)
    );
end chip_8bitaddsub;

architecture Behavioral of chip_8bitaddsub is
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
    signal n_13 : STD_LOGIC := '0';
    signal n_14 : STD_LOGIC := '0';
    signal n_15 : STD_LOGIC := '0';
    signal n_16 : STD_LOGIC := '0';
    signal n_17 : STD_LOGIC := '0';
    signal n_18 : STD_LOGIC := '0';
    signal n_19 : STD_LOGIC := '0';
    signal n_20 : STD_LOGIC := '0';
    signal n_21 : STD_LOGIC := '0';
    signal n_22 : STD_LOGIC := '0';
    signal n_23 : STD_LOGIC := '0';
    signal sub_in_24  : STD_LOGIC_VECTOR(16 downto 0) := (others => '0');
    signal sub_out_24 : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal n_25 : STD_LOGIC := '0';
    signal n_26 : STD_LOGIC := '0';
    signal n_27 : STD_LOGIC := '0';
    signal n_28 : STD_LOGIC := '0';
    signal n_29 : STD_LOGIC := '0';
    signal n_30 : STD_LOGIC := '0';
    signal n_31 : STD_LOGIC := '0';
    signal n_32 : STD_LOGIC := '0';
    signal n_33 : STD_LOGIC := '0';
    signal n_34 : STD_LOGIC := '0';
    signal n_35 : STD_LOGIC := '0';
begin

    n_9 <= entradas(0);
    n_4 <= entradas(1);
    n_26 <= entradas(2);
    n_19 <= entradas(3);
    n_31 <= entradas(4);
    n_30 <= entradas(5);
    n_35 <= entradas(6);
    n_0 <= entradas(7);
    n_11 <= entradas(8);
    n_34 <= entradas(9);
    n_14 <= entradas(10);
    n_12 <= entradas(11);
    n_28 <= entradas(12);
    n_32 <= entradas(13);
    n_33 <= entradas(14);
    n_13 <= entradas(15);
    n_6 <= entradas(16);
    n_5 <= entradas(17);

    n_1 <= n_19 xor n_5;
    n_2 <= n_31 xor n_5;
    n_3 <= sub_out_24(1);
    n_7 <= sub_out_24(6);
    n_8 <= sub_out_24(8);
    n_10 <= n_4 xor n_5;
    n_15 <= n_0 xor n_5;
    n_16 <= sub_out_24(4);
    n_17 <= sub_out_24(0);
    n_18 <= sub_out_24(5);
    n_20 <= n_9 xor n_5;
    n_21 <= sub_out_24(7);
    n_22 <= sub_out_24(2);
    n_23 <= sub_out_24(3);
    sub_in_24(0) <= n_20;
    sub_in_24(1) <= n_10;
    sub_in_24(2) <= n_29;
    sub_in_24(3) <= n_1;
    sub_in_24(4) <= n_2;
    sub_in_24(5) <= n_27;
    sub_in_24(6) <= n_25;
    sub_in_24(7) <= n_15;
    sub_in_24(8) <= n_11;
    sub_in_24(9) <= n_34;
    sub_in_24(10) <= n_14;
    sub_in_24(11) <= n_12;
    sub_in_24(12) <= n_28;
    sub_in_24(13) <= n_32;
    sub_in_24(14) <= n_33;
    sub_in_24(15) <= n_13;
    sub_in_24(16) <= n_6;
    u_24 : entity work.chip_adder8
        port map (
            entradas => sub_in_24,
            salidas  => sub_out_24
        );

    n_25 <= n_35 xor n_5;
    n_27 <= n_30 xor n_5;
    n_29 <= n_26 xor n_5;

    salidas(0) <= n_17;
    salidas(1) <= n_3;
    salidas(2) <= n_22;
    salidas(3) <= n_23;
    salidas(4) <= n_16;
    salidas(5) <= n_18;
    salidas(6) <= n_7;
    salidas(7) <= n_21;
    salidas(8) <= n_8;

end Behavioral;

------------------------------------------
-- Entidad: chip_arithmaticunit (desde arithmaticunit)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A7
-- entradas(1) => A6
-- entradas(2) => A5
-- entradas(3) => A4
-- entradas(4) => A3
-- entradas(5) => A2
-- entradas(6) => A1
-- entradas(7) => A0
-- entradas(8) => B7
-- entradas(9) => B6
-- entradas(10) => B5
-- entradas(11) => B4
-- entradas(12) => B3
-- entradas(13) => B2
-- entradas(14) => B1
-- entradas(15) => B0
-- entradas(16) => ADD
-- entradas(17) => SUB
-- entradas(18) => INC A+B
-- entradas(19) => DEC A-B
-- salidas(0)  => COUT
-- salidas(1)  => D7
-- salidas(2)  => D6
-- salidas(3)  => D5
-- salidas(4)  => D4
-- salidas(5)  => D3
-- salidas(6)  => D2
-- salidas(7)  => D1
-- salidas(8)  => D0

entity chip_arithmaticunit is
    Port (
        entradas : in  STD_LOGIC_VECTOR(19 downto 0);
        salidas  : out STD_LOGIC_VECTOR(8 downto 0)
    );
end chip_arithmaticunit;

architecture Behavioral of chip_arithmaticunit is
    signal n_0 : STD_LOGIC := '0';
    signal n_1 : STD_LOGIC := '0';
    signal n_2 : STD_LOGIC := '0';
    signal n_3 : STD_LOGIC := '0';
    signal n_4 : STD_LOGIC := '0';
    signal n_5 : STD_LOGIC := '0';
    signal sub_in_6  : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
    signal sub_out_6 : STD_LOGIC_VECTOR(0 downto 0) := (others => '0');
    signal sub_in_8  : STD_LOGIC_VECTOR(17 downto 0) := (others => '0');
    signal sub_out_8 : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal n_9 : STD_LOGIC := '0';
    signal n_10 : STD_LOGIC := '0';
    signal n_11 : STD_LOGIC := '0';
    signal n_12 : STD_LOGIC := '0';
    signal n_13 : STD_LOGIC := '0';
    signal n_14 : STD_LOGIC := '0';
    signal n_15 : STD_LOGIC := '0';
    signal n_17 : STD_LOGIC := '0';
    signal n_18 : STD_LOGIC := '0';
    signal n_19 : STD_LOGIC := '0';
    signal n_20 : STD_LOGIC := '0';
    signal n_21 : STD_LOGIC := '0';
    signal n_22 : STD_LOGIC := '0';
    signal n_23 : STD_LOGIC := '0';
    signal n_24 : STD_LOGIC := '0';
    signal n_25 : STD_LOGIC := '0';
    signal n_26 : STD_LOGIC := '0';
    signal n_27 : STD_LOGIC := '0';
    signal n_28 : STD_LOGIC := '0';
    signal n_29 : STD_LOGIC := '0';
    signal n_30 : STD_LOGIC := '0';
    signal n_31 : STD_LOGIC := '0';
    signal n_33 : STD_LOGIC := '0';
    signal n_35 : STD_LOGIC := '0';
    signal n_36 : STD_LOGIC := '0';
    signal n_37 : STD_LOGIC := '0';
    signal n_38 : STD_LOGIC := '0';
    signal sub_in_39  : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal sub_out_39 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal bus_7 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal bus_34 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
begin

    n_38 <= entradas(0);
    n_30 <= entradas(1);
    n_23 <= entradas(2);
    n_2 <= entradas(3);
    n_24 <= entradas(4);
    n_18 <= entradas(5);
    n_22 <= entradas(6);
    n_25 <= entradas(7);
    n_26 <= entradas(8);
    n_14 <= entradas(9);
    n_33 <= entradas(10);
    n_21 <= entradas(11);
    n_10 <= entradas(12);
    n_0 <= entradas(13);
    n_15 <= entradas(14);
    n_20 <= entradas(15);
    n_4 <= entradas(16);
    n_5 <= entradas(17);
    n_28 <= entradas(18);
    n_12 <= entradas(19);

    bus_7(0) <= n_26;
    bus_7(1) <= n_14;
    bus_7(2) <= n_33;
    bus_7(3) <= n_21;
    bus_7(4) <= n_10;
    bus_7(5) <= n_0;
    bus_7(6) <= n_15;
    bus_7(7) <= '0';
    bus_34(0) <= n_38;
    bus_34(1) <= n_30;
    bus_34(2) <= n_23;
    bus_34(3) <= n_2;
    bus_34(4) <= n_24;
    bus_34(5) <= n_18;
    bus_34(6) <= n_22;
    bus_34(7) <= n_25;

    n_1 <= n_5 or n_12;
    n_3 <= sub_out_39(2);
    sub_in_6(0) <= n_4;
    sub_in_6(1) <= n_5;
    sub_in_6(2) <= n_28;
    sub_in_6(3) <= n_12;
    u_6 : entity work.chip_or4
        port map (
            entradas => sub_in_6,
            salidas  => sub_out_6
        );

    sub_in_8(0) <= bus_7(0);
    sub_in_8(1) <= bus_7(1);
    sub_in_8(2) <= bus_7(2);
    sub_in_8(3) <= bus_7(3);
    sub_in_8(4) <= bus_7(4);
    sub_in_8(5) <= bus_7(5);
    sub_in_8(6) <= bus_7(6);
    sub_in_8(7) <= n_13;
    sub_in_8(8) <= bus_34(0);
    sub_in_8(9) <= bus_34(1);
    sub_in_8(10) <= bus_34(2);
    sub_in_8(11) <= bus_34(3);
    sub_in_8(12) <= bus_34(4);
    sub_in_8(13) <= bus_34(5);
    sub_in_8(14) <= bus_34(6);
    sub_in_8(15) <= bus_34(7);
    sub_in_8(16) <= n_1;
    sub_in_8(17) <= n_1;
    u_8 : entity work.chip_8bitaddsub
        port map (
            entradas => sub_in_8,
            salidas  => sub_out_8
        );

    n_9 <= sub_out_39(0);
    n_11 <= n_37;
    n_13 <= n_31 or n_12;
    n_17 <= sub_out_39(6);
    n_19 <= sub_out_39(4);
    n_27 <= sub_out_39(1);
    n_29 <= sub_out_39(3);
    n_31 <= n_20 or n_28;
    n_35 <= sub_out_39(5);
    n_36 <= sub_out_39(7);
    n_37 <= sub_out_6(0) and sub_out_8(0);
    sub_in_39(0) <= sub_out_8(1);
    sub_in_39(1) <= sub_out_8(2);
    sub_in_39(2) <= sub_out_8(3);
    sub_in_39(3) <= sub_out_8(4);
    sub_in_39(4) <= sub_out_8(5);
    sub_in_39(5) <= sub_out_8(6);
    sub_in_39(6) <= sub_out_8(7);
    sub_in_39(7) <= sub_out_8(8);
    sub_in_39(8) <= sub_out_6(0);
    u_39 : entity work.chip_8buffer
        port map (
            entradas => sub_in_39,
            salidas  => sub_out_39
        );


    salidas(0) <= n_11;
    salidas(1) <= n_9;
    salidas(2) <= n_27;
    salidas(3) <= n_3;
    salidas(4) <= n_29;
    salidas(5) <= n_19;
    salidas(6) <= n_35;
    salidas(7) <= n_17;
    salidas(8) <= n_36;

end Behavioral;

------------------------------------------
-- Entidad: chip_zeroflag (desde zeroflag)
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
-- salidas(0)  => ZERO FLAG

entity chip_zeroflag is
    Port (
        entradas : in  STD_LOGIC_VECTOR(7 downto 0);
        salidas  : out STD_LOGIC_VECTOR(0 downto 0)
    );
end chip_zeroflag;

architecture Behavioral of chip_zeroflag is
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
    signal n_13 : STD_LOGIC := '0';
    signal n_14 : STD_LOGIC := '0';
    signal n_15 : STD_LOGIC := '0';
    signal n_16 : STD_LOGIC := '0';
    signal n_17 : STD_LOGIC := '0';
    signal n_18 : STD_LOGIC := '0';
    signal n_19 : STD_LOGIC := '0';
    signal n_20 : STD_LOGIC := '0';
    signal n_21 : STD_LOGIC := '0';
    signal n_22 : STD_LOGIC := '0';
    signal n_23 : STD_LOGIC := '0';
begin

    n_13 <= entradas(0);
    n_7 <= entradas(1);
    n_15 <= entradas(2);
    n_3 <= entradas(3);
    n_9 <= entradas(4);
    n_10 <= entradas(5);
    n_12 <= entradas(6);
    n_0 <= entradas(7);

    n_1 <= not n_10;
    n_2 <= n_11 and n_19;
    n_4 <= not n_3;
    n_5 <= not n_7;
    n_6 <= not n_13;
    n_8 <= n_2 and n_4;
    n_11 <= n_6 and n_5;
    n_14 <= n_23;
    n_16 <= n_22 and n_20;
    n_17 <= n_8 and n_18;
    n_18 <= not n_9;
    n_19 <= not n_15;
    n_20 <= not n_12;
    n_21 <= not n_0;
    n_22 <= n_17 and n_1;
    n_23 <= n_16 and n_21;

    salidas(0) <= n_14;

end Behavioral;

------------------------------------------
-- Entidad: chip_alu (desde alu)
------------------------------------------
library IEEE;
use IEEE.STD_LOGIC_1164.ALL;

-- entradas(0) => A7
-- entradas(1) => A6
-- entradas(2) => A5
-- entradas(3) => A4
-- entradas(4) => A3
-- entradas(5) => A2
-- entradas(6) => A1
-- entradas(7) => A0
-- entradas(8) => B7
-- entradas(9) => B6
-- entradas(10) => B5
-- entradas(11) => B4
-- entradas(12) => B3
-- entradas(13) => B2
-- entradas(14) => B1
-- entradas(15) => B0
-- entradas(16) => ADD
-- entradas(17) => SUB
-- entradas(18) => INC
-- entradas(19) => DEC
-- entradas(20) => NOT
-- entradas(21) => AND
-- entradas(22) => OR
-- entradas(23) => XOR
-- salidas(0)  => A>B
-- salidas(1)  => A=B
-- salidas(2)  => A<B
-- salidas(3)  => COUT
-- salidas(4)  => ZERO FLAG
-- salidas(5)  => D7
-- salidas(6)  => D6
-- salidas(7)  => D5
-- salidas(8)  => D4
-- salidas(9)  => D3
-- salidas(10)  => D2
-- salidas(11)  => D1
-- salidas(12)  => D0

entity chip_alu is
    Port (
        entradas : in  STD_LOGIC_VECTOR(23 downto 0);
        salidas  : out STD_LOGIC_VECTOR(12 downto 0)
    );
end chip_alu;

architecture Behavioral of chip_alu is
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
    signal n_12 : STD_LOGIC := '0';
    signal n_13 : STD_LOGIC := '0';
    signal n_14 : STD_LOGIC := '0';
    signal n_15 : STD_LOGIC := '0';
    signal n_16 : STD_LOGIC := '0';
    signal n_22 : STD_LOGIC := '0';
    signal n_23 : STD_LOGIC := '0';
    signal n_24 : STD_LOGIC := '0';
    signal n_25 : STD_LOGIC := '0';
    signal sub_in_26  : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
    signal sub_out_26 : STD_LOGIC_VECTOR(0 downto 0) := (others => '0');
    signal n_27 : STD_LOGIC := '0';
    signal sub_in_28  : STD_LOGIC_VECTOR(3 downto 0) := (others => '0');
    signal sub_out_28 : STD_LOGIC_VECTOR(0 downto 0) := (others => '0');
    signal sub_in_29  : STD_LOGIC_VECTOR(19 downto 0) := (others => '0');
    signal sub_out_29 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal n_30 : STD_LOGIC := '0';
    signal n_31 : STD_LOGIC := '0';
    signal n_32 : STD_LOGIC := '0';
    signal n_33 : STD_LOGIC := '0';
    signal n_34 : STD_LOGIC := '0';
    signal n_35 : STD_LOGIC := '0';
    signal n_36 : STD_LOGIC := '0';
    signal n_37 : STD_LOGIC := '0';
    signal sub_in_39  : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal sub_out_39 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal sub_in_40  : STD_LOGIC_VECTOR(15 downto 0) := (others => '0');
    signal sub_out_40 : STD_LOGIC_VECTOR(2 downto 0) := (others => '0');
    signal n_41 : STD_LOGIC := '0';
    signal n_42 : STD_LOGIC := '0';
    signal n_43 : STD_LOGIC := '0';
    signal n_44 : STD_LOGIC := '0';
    signal n_45 : STD_LOGIC := '0';
    signal n_46 : STD_LOGIC := '0';
    signal n_47 : STD_LOGIC := '0';
    signal n_48 : STD_LOGIC := '0';
    signal n_50 : STD_LOGIC := '0';
    signal n_51 : STD_LOGIC := '0';
    signal n_52 : STD_LOGIC := '0';
    signal n_53 : STD_LOGIC := '0';
    signal n_54 : STD_LOGIC := '0';
    signal n_55 : STD_LOGIC := '0';
    signal n_56 : STD_LOGIC := '0';
    signal n_57 : STD_LOGIC := '0';
    signal sub_in_58  : STD_LOGIC_VECTOR(19 downto 0) := (others => '0');
    signal sub_out_58 : STD_LOGIC_VECTOR(8 downto 0) := (others => '0');
    signal sub_in_61  : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal sub_out_61 : STD_LOGIC_VECTOR(0 downto 0) := (others => '0');
    signal n_63 : STD_LOGIC := '0';
    signal bus_11 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal bus_21 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
    signal bus_49 : STD_LOGIC_VECTOR(7 downto 0) := (others => '0');
begin

    n_0 <= entradas(0);
    n_36 <= entradas(1);
    n_1 <= entradas(2);
    n_2 <= entradas(3);
    n_3 <= entradas(4);
    n_4 <= entradas(5);
    n_5 <= entradas(6);
    n_6 <= entradas(7);
    n_31 <= entradas(8);
    n_30 <= entradas(9);
    n_32 <= entradas(10);
    n_33 <= entradas(11);
    n_34 <= entradas(12);
    n_35 <= entradas(13);
    n_37 <= entradas(14);
    n_15 <= entradas(15);
    n_16 <= entradas(16);
    n_46 <= entradas(17);
    n_45 <= entradas(18);
    n_47 <= entradas(19);
    n_44 <= entradas(20);
    n_43 <= entradas(21);
    n_42 <= entradas(22);
    n_41 <= entradas(23);

    bus_11(0) <= sub_out_39(0);
    bus_11(1) <= sub_out_39(1);
    bus_11(2) <= sub_out_39(2);
    bus_11(3) <= sub_out_39(3);
    bus_11(4) <= sub_out_39(4);
    bus_11(5) <= sub_out_39(5);
    bus_11(6) <= sub_out_39(6);
    bus_11(7) <= sub_out_39(7);
    bus_21(0) <= n_0;
    bus_21(1) <= n_36;
    bus_21(2) <= n_1;
    bus_21(3) <= n_2;
    bus_21(4) <= n_3;
    bus_21(5) <= n_4;
    bus_21(6) <= n_5;
    bus_21(7) <= n_6;
    bus_49(0) <= n_31;
    bus_49(1) <= n_30;
    bus_49(2) <= n_32;
    bus_49(3) <= n_33;
    bus_49(4) <= n_34;
    bus_49(5) <= n_35;
    bus_49(6) <= n_37;
    bus_49(7) <= n_15;

    n_7 <= sub_out_58(1) or sub_out_29(0);
    n_8 <= sub_out_58(2) or sub_out_29(1);
    n_9 <= sub_out_58(3) or sub_out_29(2);
    n_10 <= sub_out_58(4) or sub_out_29(3);
    n_12 <= sub_out_58(5) or sub_out_29(4);
    n_13 <= sub_out_58(6) or sub_out_29(5);
    n_14 <= sub_out_58(7) or sub_out_29(6);
    n_22 <= sub_out_58(0);
    n_23 <= sub_out_40(2);
    n_24 <= sub_out_40(1);
    n_25 <= sub_out_28(0) or sub_out_26(0);
    sub_in_26(0) <= n_44;
    sub_in_26(1) <= n_43;
    sub_in_26(2) <= n_42;
    sub_in_26(3) <= n_41;
    u_26 : entity work.chip_or4
        port map (
            entradas => sub_in_26,
            salidas  => sub_out_26
        );

    n_27 <= sub_out_40(0);
    sub_in_28(0) <= n_16;
    sub_in_28(1) <= n_46;
    sub_in_28(2) <= n_45;
    sub_in_28(3) <= n_47;
    u_28 : entity work.chip_or4
        port map (
            entradas => sub_in_28,
            salidas  => sub_out_28
        );

    sub_in_29(0) <= bus_21(0);
    sub_in_29(1) <= bus_21(1);
    sub_in_29(2) <= bus_21(2);
    sub_in_29(3) <= bus_21(3);
    sub_in_29(4) <= bus_21(4);
    sub_in_29(5) <= bus_21(5);
    sub_in_29(6) <= bus_21(6);
    sub_in_29(7) <= bus_21(7);
    sub_in_29(8) <= bus_49(0);
    sub_in_29(9) <= bus_49(1);
    sub_in_29(10) <= bus_49(2);
    sub_in_29(11) <= bus_49(3);
    sub_in_29(12) <= bus_49(4);
    sub_in_29(13) <= bus_49(5);
    sub_in_29(14) <= bus_49(6);
    sub_in_29(15) <= bus_49(7);
    sub_in_29(16) <= n_44;
    sub_in_29(17) <= n_43;
    sub_in_29(18) <= n_42;
    sub_in_29(19) <= n_41;
    u_29 : entity work.chip_logicchip
        port map (
            entradas => sub_in_29,
            salidas  => sub_out_29
        );

    sub_in_39(0) <= n_7;
    sub_in_39(1) <= n_8;
    sub_in_39(2) <= n_9;
    sub_in_39(3) <= n_10;
    sub_in_39(4) <= n_12;
    sub_in_39(5) <= n_13;
    sub_in_39(6) <= n_14;
    sub_in_39(7) <= n_63;
    sub_in_39(8) <= n_25;
    u_39 : entity work.chip_8buffer
        port map (
            entradas => sub_in_39,
            salidas  => sub_out_39
        );

    sub_in_40(0) <= bus_21(0);
    sub_in_40(1) <= bus_21(1);
    sub_in_40(2) <= bus_21(2);
    sub_in_40(3) <= bus_21(3);
    sub_in_40(4) <= bus_21(4);
    sub_in_40(5) <= bus_21(5);
    sub_in_40(6) <= bus_21(6);
    sub_in_40(7) <= bus_21(7);
    sub_in_40(8) <= bus_49(0);
    sub_in_40(9) <= bus_49(1);
    sub_in_40(10) <= bus_49(2);
    sub_in_40(11) <= bus_49(3);
    sub_in_40(12) <= bus_49(4);
    sub_in_40(13) <= bus_49(5);
    sub_in_40(14) <= bus_49(6);
    sub_in_40(15) <= bus_49(7);
    u_40 : entity work.chip_8bitcomp
        port map (
            entradas => sub_in_40,
            salidas  => sub_out_40
        );

    n_48 <= sub_out_61(0);
    n_50 <= bus_11(0);
    n_51 <= bus_11(1);
    n_52 <= bus_11(2);
    n_53 <= bus_11(3);
    n_54 <= bus_11(4);
    n_55 <= bus_11(5);
    n_56 <= bus_11(6);
    n_57 <= bus_11(7);
    sub_in_58(0) <= bus_21(0);
    sub_in_58(1) <= bus_21(1);
    sub_in_58(2) <= bus_21(2);
    sub_in_58(3) <= bus_21(3);
    sub_in_58(4) <= bus_21(4);
    sub_in_58(5) <= bus_21(5);
    sub_in_58(6) <= bus_21(6);
    sub_in_58(7) <= bus_21(7);
    sub_in_58(8) <= bus_49(0);
    sub_in_58(9) <= bus_49(1);
    sub_in_58(10) <= bus_49(2);
    sub_in_58(11) <= bus_49(3);
    sub_in_58(12) <= bus_49(4);
    sub_in_58(13) <= bus_49(5);
    sub_in_58(14) <= bus_49(6);
    sub_in_58(15) <= bus_49(7);
    sub_in_58(16) <= n_16;
    sub_in_58(17) <= n_46;
    sub_in_58(18) <= n_45;
    sub_in_58(19) <= n_47;
    u_58 : entity work.chip_arithmaticunit
        port map (
            entradas => sub_in_58,
            salidas  => sub_out_58
        );

    sub_in_61(0) <= bus_11(0);
    sub_in_61(1) <= bus_11(1);
    sub_in_61(2) <= bus_11(2);
    sub_in_61(3) <= bus_11(3);
    sub_in_61(4) <= bus_11(4);
    sub_in_61(5) <= bus_11(5);
    sub_in_61(6) <= bus_11(6);
    sub_in_61(7) <= bus_11(7);
    u_61 : entity work.chip_zeroflag
        port map (
            entradas => sub_in_61,
            salidas  => sub_out_61
        );

    n_63 <= sub_out_58(8) or sub_out_29(7);

    salidas(0) <= n_27;
    salidas(1) <= n_24;
    salidas(2) <= n_23;
    salidas(3) <= n_22;
    salidas(4) <= n_48;
    salidas(5) <= n_50;
    salidas(6) <= n_51;
    salidas(7) <= n_52;
    salidas(8) <= n_53;
    salidas(9) <= n_54;
    salidas(10) <= n_55;
    salidas(11) <= n_56;
    salidas(12) <= n_57;

end Behavioral;

