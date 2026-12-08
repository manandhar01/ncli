import { SelectQueryBuilder } from 'typeorm';
import { ListConfigOptionsDto } from '../../common/dtos/list.config.options.dto';
import { OwnershipScope } from '../../common/libraries/ownership.scope';
import { ProcessCommonList } from '../../common/libraries/process.common.list';
import { ItemCategoryListFilterDto } from '../dtos/item.category.list.filter.dto';
import { ItemCategoryEntity } from '../entities/item.category.entity';

export class ProcessItemCategoryList extends ProcessCommonList<ItemCategoryEntity> {
    protected entity: new () => ItemCategoryEntity = ItemCategoryEntity;
    protected payload: ItemCategoryListFilterDto;

    protected config: ListConfigOptionsDto<ItemCategoryEntity> = {
        searchableColumns: [],
        orderBy: 'created_at',
        orderDirection: 'DESC',
    };

    constructor(private readonly scope: OwnershipScope) {
        super();
    }

    async process(payload: ItemCategoryListFilterDto) {
        this.payload = { ...payload };
        return this.handle();
    }

    protected applyCustomFilters(qb: SelectQueryBuilder<ItemCategoryEntity>) {
        this.scope.applyTo(qb);
    }
}
