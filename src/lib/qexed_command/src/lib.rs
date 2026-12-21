pub mod permission;
pub struct Command{
    /// 命名空间
    pub namespace:String,
    /// 命令名
    pub name:String,
    /// 权限组要求
    pub permission:Option<permission::Permission>,
    /// 描述
    pub description:Option<String>,
    /// 子命令
    pub sub_command:Option<Vec<SubCommand>>,
    // 参数列表
    // TODO: 暂未实现,这里的预期设想是类似Python的dict
    // pub param:
}
pub struct SubCommand{
    

}