use super::*;

#[test]
fn the_task_form_on_this_page_comes_back_here_with_its_project() {
    let row = task_form_row(TaskFormOptions::default(), "7", "/here/7");

    assert_eq!(row.action, "/tasks");
    assert_eq!(row.form.project_id, "7");
    assert_eq!(row.form.return_to, "/here/7");
}
