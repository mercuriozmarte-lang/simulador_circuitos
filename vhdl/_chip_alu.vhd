-- Generado automaticamente desde el simulador Rust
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
    signal n_24 : STD_LOGIC := '0';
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
    signal n_36 : STD_LOGIC := '0';
    signal n_37 : STD_LOGIC := '0';
    signal n_38 : STD_LOGIC := '0';
    signal n_39 : STD_LOGIC := '0';
    signal n_40 : STD_LOGIC := '0';
    signal n_41 : STD_LOGIC := '0';
    signal n_42 : STD_LOGIC := '0';
    signal n_43 : STD_LOGIC := '0';
    signal n_44 : STD_LOGIC := '0';
    signal n_45 : STD_LOGIC := '0';
    signal n_46 : STD_LOGIC := '0';
    signal n_47 : STD_LOGIC := '0';
    signal n_48 : STD_LOGIC := '0';
    signal n_49 : STD_LOGIC := '0';
    signal n_50 : STD_LOGIC := '0';
    signal n_51 : STD_LOGIC := '0';
    signal n_52 : STD_LOGIC := '0';
    signal n_53 : STD_LOGIC := '0';
    signal n_54 : STD_LOGIC := '0';
    signal n_55 : STD_LOGIC := '0';
    signal n_56 : STD_LOGIC := '0';
    signal n_57 : STD_LOGIC := '0';
    signal n_58 : STD_LOGIC := '0';
    signal n_59 : STD_LOGIC := '0';
    signal n_60 : STD_LOGIC := '0';
    signal n_61 : STD_LOGIC := '0';
    signal n_62 : STD_LOGIC := '0';
    signal n_63 : STD_LOGIC := '0';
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

    n_7 <= n_58 or n_29;
    n_8 <= n_58 or n_29;
    n_9 <= n_58 or n_29;
    n_10 <= n_58 or n_29;
    n_11 <= '0';
    n_12 <= n_58 or n_29;
    n_13 <= n_58 or n_29;
    n_14 <= n_58 or n_29;
    n_17 <= '0';
    n_18 <= '0';
    n_19 <= '0';
    n_20 <= '0';
    n_21 <= '0';
    n_22 <= n_58;
    n_23 <= n_40;
    n_24 <= n_40;
    n_25 <= n_28 or n_26;
    n_26 <= '0';
    n_27 <= n_40;
    n_28 <= '0';
    n_29 <= '0';
    n_38 <= '0';
    n_39 <= '0';
    n_40 <= '0';
    n_48 <= n_61;
    n_49 <= '0';
    n_50 <= n_59;
    n_51 <= n_59;
    n_52 <= n_59;
    n_53 <= n_59;
    n_54 <= n_59;
    n_55 <= n_59;
    n_56 <= n_59;
    n_57 <= n_59;
    n_58 <= '0';
    n_59 <= '0';
    n_60 <= '0';
    n_61 <= '0';
    n_62 <= '0';
    n_63 <= n_58 or n_29;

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
