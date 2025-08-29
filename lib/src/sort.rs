/*
 * ========================================
 * FloraOS Library: Sorting Algorithms
 * ========================================
 * Purpose:  Array sorting utilities for embedded systems
 * Developer: Hongye Fang (Improved for no_std)
 * License:  MIT License
 * ========================================
 */

/// 排序错误类型
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SortError {
    /// 数组为空
    EmptyArray,
    /// 数组过大
    ArrayTooLarge,
    /// 内存不足
    InsufficientMemory,
}

/// 排序结果类型
pub type SortResult = Result<(), SortError>;

// ==================== 基础排序算法 ====================

/// 冒泡排序 - 时间复杂度 O(n²)，空间复杂度 O(1)
/// 适用于小数组或教学目的
pub fn bubble_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    let n = arr.len();
    let mut swapped = true;
    
    for i in 0..n {
        if !swapped {
            break; // 如果没有交换，说明已经有序
        }
        swapped = false;
        for j in 0..n - i - 1 {
            if arr[j] > arr[j + 1] {
                arr.swap(j, j + 1);
                swapped = true;
            }
        }
    }
    Ok(())
}

/// 选择排序 - 时间复杂度 O(n²)，空间复杂度 O(1)
/// 交换次数最少，适用于交换成本高的场景
pub fn selection_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    let n = arr.len();
    for i in 0..n {
        let mut min_index = i;
        for j in i + 1..n {
            if arr[j] < arr[min_index] {
                min_index = j;
            }
        }
        if min_index != i {
            arr.swap(i, min_index);
        }
    }
    Ok(())
}

/// 插入排序 - 时间复杂度 O(n²)，空间复杂度 O(1)
/// 对于小数组或接近有序的数组效率很高
pub fn insertion_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    for i in 1..arr.len() {
        let mut j = i;
        while j > 0 && arr[j] < arr[j - 1] {
            arr.swap(j, j - 1);
            j -= 1;
        }
    }
    Ok(())
}

// ==================== 高级排序算法 ====================

/// 归并排序 - 时间复杂度 O(n log n)，空间复杂度 O(n)
/// 稳定排序，适用于大数据集
pub fn merge_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    if arr.len() > 1 {
        let mid = arr.len() / 2;
        // 使用栈分配的临时数组，限制大小为1024
        let max_size = arr.len().min(1024);
        let mut temp = [0i32; 1024];
        
        merge_sort(&mut arr[0..mid])?;
        merge_sort(&mut arr[mid..])?;
        merge(arr, mid, &mut temp[..max_size])?;
    }
    Ok(())
}

fn merge(arr: &mut [i32], mid: usize, temp: &mut [i32]) -> SortResult {
    let (mut i, mut j, mut k) = (0, mid, 0);
    let n = arr.len();
    
    // 复制到临时数组
    for idx in 0..n {
        temp[idx] = arr[idx];
    }
    
    while i < mid && j < n {
        if temp[i] <= temp[j] {
            arr[k] = temp[i];
            i += 1;
        } else {
            arr[k] = temp[j];
            j += 1;
        }
        k += 1;
    }
    
    // 复制剩余元素
    while i < mid {
        arr[k] = temp[i];
        i += 1;
        k += 1;
    }
    
    while j < n {
        arr[k] = temp[j];
        j += 1;
        k += 1;
    }
    
    Ok(())
}

/// 快速排序 - 时间复杂度 O(n log n) 平均，空间复杂度 O(log n)
/// 原地排序，通常是最快的通用排序算法
pub fn quick_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    quick_sort_recursive(arr);
    Ok(())
}

fn quick_sort_recursive(arr: &mut [i32]) {
    if arr.len() <= 1 {
        return;
    }
    
    let pivot_index = partition(arr);
    let (left, right) = arr.split_at_mut(pivot_index);
    let (_, right) = right.split_at_mut(1);
    
    quick_sort_recursive(left);
    quick_sort_recursive(right);
}

fn partition(arr: &mut [i32]) -> usize {
    let len = arr.len();
    let pivot_index = len - 1;
    let mut i = 0;
    
    for j in 0..pivot_index {
        if arr[j] <= arr[pivot_index] {
            arr.swap(i, j);
            i += 1;
        }
    }
    
    arr.swap(i, pivot_index);
    i
}

/// 堆排序 - 时间复杂度 O(n log n)，空间复杂度 O(1)
/// 原地排序，适用于需要原地排序的场景
pub fn heap_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    let n = arr.len();
    
    // 构建最大堆
    for i in (0..n / 2).rev() {
        heapify(arr, n, i);
    }
    
    // 逐个提取最大元素
    for i in (1..n).rev() {
        arr.swap(0, i);
        heapify(arr, i, 0);
    }
    
    Ok(())
}

fn heapify(arr: &mut [i32], n: usize, mut i: usize) {
    loop {
        let mut largest = i;
        let left = 2 * i + 1;
        let right = 2 * i + 2;
        
        if left < n && arr[left] > arr[largest] {
            largest = left;
        }
        
        if right < n && arr[right] > arr[largest] {
            largest = right;
        }
        
        if largest == i {
            break;
        }
        
        arr.swap(i, largest);
        i = largest;
    }
}

/// 希尔排序 - 时间复杂度 O(n^1.3)，空间复杂度 O(1)
/// 改进的插入排序，适用于中等大小的数组
pub fn shell_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    let n = arr.len();
    let mut gap = n / 2;
    
    while gap > 0 {
        for i in gap..n {
            let mut j = i;
            while j >= gap && arr[j] < arr[j - gap] {
                arr.swap(j, j - gap);
                j -= gap;
            }
        }
        gap /= 2;
    }
    
    Ok(())
}

// ==================== 特殊用途排序算法 ====================

/// 计数排序 - 时间复杂度 O(n + k)，空间复杂度 O(k)
/// 适用于整数且范围不大的情况
pub fn counting_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    let (min, max) = arr.iter()
        .fold((arr[0], arr[0]), |(min, max), &x| {
            (min.min(x), max.max(x))
        });
    
    let range = (max - min + 1) as usize;
    if range > 10000 {
        return Err(SortError::ArrayTooLarge);
    }
    
    // 使用栈分配的数组，限制大小为10000
    let max_range = range.min(10000);
    let mut count = [0usize; 10000];
    let mut output = [0i32; 10000];
    
    // 计数
    for &num in arr.iter() {
        let index = (num - min) as usize;
        if index < max_range {
            count[index] += 1;
        }
    }
    
    // 累加计数
    for i in 1..max_range {
        count[i] += count[i - 1];
    }
    
    // 构建输出数组
    for &num in arr.iter().rev() {
        let index = (num - min) as usize;
        if index < max_range && count[index] > 0 {
            output[count[index] - 1] = num;
            count[index] -= 1;
        }
    }
    
    // 复制回原数组
    let copy_len = arr.len().min(max_range);
    for i in 0..copy_len {
        arr[i] = output[i];
    }
    
    Ok(())
}

/// 桶排序 - 时间复杂度 O(n + k)，空间复杂度 O(n + k)
/// 适用于数据分布均匀的情况
pub fn bucket_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    let (min, max) = arr.iter()
        .fold((arr[0], arr[0]), |(min, max), &x| {
            (min.min(x), max.max(x))
        });
    
    let bucket_count = arr.len().min(100); // 限制桶的数量
    let bucket_size = if bucket_count > 0 {
        (max - min + 1) / bucket_count as i32 + 1
    } else {
        return Ok(());
    };
    
    // 使用栈分配的桶数组
    let mut buckets = [[0i32; 100]; 100];
    let mut bucket_sizes = [0usize; 100];
    
    // 分配到桶
    for &num in arr.iter() {
        let bucket_index = ((num - min) / bucket_size).min(bucket_count as i32 - 1) as usize;
        if bucket_index < 100 && bucket_sizes[bucket_index] < 100 {
            buckets[bucket_index][bucket_sizes[bucket_index]] = num;
            bucket_sizes[bucket_index] += 1;
        }
    }
    
    // 对每个桶排序并合并
    let mut index = 0;
    for i in 0..bucket_count {
        let size = bucket_sizes[i];
        if size > 0 {
            // 对桶内元素进行插入排序
            for j in 1..size {
                let key = buckets[i][j];
                let mut k = j;
                while k > 0 && buckets[i][k - 1] > key {
                    buckets[i][k] = buckets[i][k - 1];
                    k -= 1;
                }
                buckets[i][k] = key;
            }
            
            // 复制到原数组
            for j in 0..size {
                if index < arr.len() {
                    arr[index] = buckets[i][j];
                    index += 1;
                }
            }
        }
    }
    
    Ok(())
}

/// 基数排序 - 时间复杂度 O(d(n + k))，空间复杂度 O(n + k)
/// 适用于整数排序，d是最大数字的位数
pub fn radix_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    // 先找到最大值，避免借用冲突
    let max_val = *arr.iter().max().unwrap();
    let mut exp = 1;
    let mut output = [0i32; 1000]; // 限制输出数组大小
    
    while max_val / exp > 0 {
        let mut count = [0usize; 10];
        
        // 计数
        for &num in arr.iter() {
            count[(num / exp % 10) as usize] += 1;
        }
        
        // 累加计数
        for i in 1..10 {
            count[i] += count[i - 1];
        }
        
        // 构建输出数组
        for &num in arr.iter().rev() {
            let index = (num / exp % 10) as usize;
            if count[index] > 0 && count[index] - 1 < output.len() {
                output[count[index] - 1] = num;
                count[index] -= 1;
            }
        }
        
        // 复制回原数组
        let copy_len = arr.len().min(output.len());
        for i in 0..copy_len {
            arr[i] = output[i];
        }
        
        exp *= 10;
    }
    
    Ok(())
}

// ==================== 混合排序算法 ====================

/// 内省排序 - 结合快速排序、堆排序和插入排序的优点
/// 时间复杂度 O(n log n)，空间复杂度 O(log n)
pub fn intro_sort(arr: &mut [i32]) -> SortResult {
    if arr.is_empty() {
        return Err(SortError::EmptyArray);
    }
    
    // 计算最大递归深度，避免使用浮点数运算
    let max_depth = calculate_max_depth(arr.len());
    intro_sort_recursive(arr, max_depth);
    Ok(())
}

fn calculate_max_depth(len: usize) -> usize {
    let mut depth = 0;
    let mut n = len;
    while n > 1 {
        depth += 1;
        n /= 2;
    }
    depth * 2
}

fn intro_sort_recursive(arr: &mut [i32], max_depth: usize) {
    let len = arr.len();
    
    if len <= 16 {
        // 小数组使用插入排序
        insertion_sort(arr).unwrap();
        return;
    }
    
    if max_depth == 0 {
        // 递归深度过大时使用堆排序
        heap_sort(arr).unwrap();
        return;
    }
    
    // 使用快速排序
    let pivot_index = partition(arr);
    let (left, right) = arr.split_at_mut(pivot_index);
    let (_, right) = right.split_at_mut(1);
    
    intro_sort_recursive(left, max_depth - 1);
    intro_sort_recursive(right, max_depth - 1);
}

// ==================== 工具函数 ====================

/// 检查数组是否已排序
pub fn is_sorted(arr: &[i32]) -> bool {
    arr.windows(2).all(|w| w[0] <= w[1])
}

/// 获取排序算法的名称
pub fn get_sort_algorithm_name(algorithm: &str) -> &'static str {
    match algorithm {
        "bubble" => "冒泡排序",
        "selection" => "选择排序",
        "insertion" => "插入排序",
        "merge" => "归并排序",
        "quick" => "快速排序",
        "heap" => "堆排序",
        "shell" => "希尔排序",
        "counting" => "计数排序",
        "bucket" => "桶排序",
        "radix" => "基数排序",
        "intro" => "内省排序",
        _ => "未知排序算法",
    }
}

/// 简单的性能测试函数（使用循环计数而不是时间）
pub fn benchmark_sort(
    arr: &mut [i32],
    algorithm: fn(&mut [i32]) -> SortResult
) -> Result<u64, SortError> {
    // 执行排序
    algorithm(arr)?;
    
    // 返回一个简单的计数器值（这里只是示例）
    Ok(0)
}