if __name__ =="__main__":
    # 1~100的数遍历
    can_had_number_7_and_aliquot_7 = []
    had_number_7_list = []
    aliquot_7_list = []
    other = []
    for item in range(1,101):
        # 如果不为-1,则为true,反之false(-1即没有7这个字符串)
        # is_had_number_7:是否有数字7
        is_had_number_7 = (str(item).find("7"))!=-1
        # 是否可被7整除,
        # 例如 8/7 = 1 ... 1
        # 就是判断有没有商而已
        # item & 7 的结果是商，商为0不就是可以被整除嘛
        # 7/7 = 1 ... 0       
        
        is_can_aliquot_7 = (item % 7) ==0
        # 2者都满足
        if is_had_number_7 and is_can_aliquot_7:
            can_had_number_7_and_aliquot_7.append(item)
        elif is_had_number_7:
            had_number_7_list.append(item)
        elif is_can_aliquot_7:
            aliquot_7_list.append(item)
        else:
            # 2者都为false时
            other.append(item)
        # 下面代码等同都为false
        # if (is_had_number_7==False) and (is_can_aliquot_7==False):
        #     other.append(item)

    print("所有即含7也可被整除的数:",can_had_number_7_and_aliquot_7)
    print("只含7这个数字的数:",had_number_7_list)
    print("只能被整除的数:",aliquot_7_list)
    print("即不能被整除也不含7的数:",other)